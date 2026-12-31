use quote::quote;
use syn::visit_mut::VisitMut;
use syn::{
    AttrStyle, Attribute, Generics, Ident, ImplItem, Item, ItemImpl, ItemUse, Signature, Type,
    TypeParamBound, Visibility, WherePredicate, parse_quote,
};

use crate::names::private_trait_ident;
use crate::parse_internal;
use crate::types::attributes::{BuilderAttribute, BuilderTarget, FunctionAttributes};
use crate::types::blanket_trait::{AssocType, BlanketTraitBuilder, LoweredMethod};
use crate::types::cgp_fn::{BuilderStepSource, to_builder_items};
use crate::types::cgp_module::{ModuleTypeNames, RewriteModuleTypes, without_defaults};
use crate::types::implicits::ImplicitBound;

/// A `pub` module function's `#[builder]`, with what its step needs from the function.
pub struct ModuleBuilderStep {
    /// The `#[builder]` attribute.
    pub builder: BuilderAttribute,
    /// The function's signature after the module types' rewrite, without its `#[implicit]`
    /// arguments, so a module type reads `Self::Amount`.
    pub source_sig: Signature,
    /// The function's `#[cfg]` attributes, which the step's trait and impl take.
    pub cfg_attrs: Vec<Attribute>,
}

/// A `#[cgp_module]` module whose items passed the checks, with its module types emitted and its
/// functions lowered to methods.
pub struct PreprocessedItemCgpModule {
    /// The generated trait's name.
    pub ident: Ident,
    /// The module's name.
    pub mod_ident: Ident,
    /// The module's visibility, which the glob re-export takes.
    pub vis: Visibility,
    /// The attributes that stay on the module, outer and inner, such as its doc comment.
    pub mod_attrs: Vec<Attribute>,
    /// The attributes copied onto both traits and both impls, such as `#[async_trait]`.
    pub shared_attrs: Vec<Attribute>,
    /// The companion attributes for the traits, with module types as projections on `Self`.
    pub trait_attributes: FunctionAttributes,
    /// The companion attributes for the impls, with module types as their aliases over `Self`.
    pub impl_attributes: FunctionAttributes,
    /// The `#[generics]` parameters, which both traits take.
    pub generics: Generics,
    /// The `#[generics]` parameters without their defaults, which both impls take, since an impl
    /// rejects a default.
    pub impl_generics: Generics,
    /// The `use` declarations, kept as written.
    pub uses: Vec<ItemUse>,
    /// The module types that move into the inner module: each struct and enum with parameters.
    pub inner_items: Vec<Item>,
    /// Each other module type's own item, and each alias, in the module's order.
    pub type_items: Vec<Item>,
    /// The `pub` module types, as associated types of the public trait.
    pub assoc_types: Vec<AssocType>,
    /// The `#[bounds]` predicates, which both impls take last.
    pub bounds_predicates: Vec<WherePredicate>,
    /// The `pub` functions.
    pub public_methods: Vec<LoweredMethod>,
    /// The private functions.
    pub private_methods: Vec<LoweredMethod>,
    /// The bounds of every function's `#[implicit]` arguments, one for each argument.
    pub implicit_bounds: Vec<ImplicitBound>,
    /// The `#[handle_error]` bounds of every function, each once.
    pub error_bounds: Vec<TypeParamBound>,
    /// The `#[handle_log]` bounds of every function, each once.
    pub log_bounds: Vec<TypeParamBound>,
    /// The `pub` functions' builder steps.
    pub builder_steps: Vec<ModuleBuilderStep>,
    /// The module's types, for the rewrite of the impls' predicates.
    pub names: ModuleTypeNames,
}

impl PreprocessedItemCgpModule {
    /// The private module, with the module types, the traits, and their impls, followed by the
    /// glob re-export under the module's visibility.
    ///
    /// Postcondition: the result is the private module and then the re-export; the module holds the
    /// `use` declarations, the inner module exactly when a type moves into it, the other types, the
    /// public trait and its impl, and the private trait and its impl exactly when the module has
    /// private functions; the re-export carries `#[allow(unused_imports)]` exactly when the module
    /// is not `pub`; no impl predicate names a `pub` module type as `Self::T`; each builder step's
    /// trait and impl follow the traits.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let public_ident = &self.ident;
        let private_ident = self.private_ident();
        let mod_ident = &self.mod_ident;

        let public_doc = format!("The trait for the `{mod_ident}` module.");
        let private_doc = format!("The private functions of the `{mod_ident}` module.");

        let public_vis: Visibility = parse_quote!(pub);
        let private_vis = Visibility::Inherited;

        let public_trait = self
            .builder(
                public_ident,
                &public_vis,
                &self.generics,
                &self.trait_attributes,
                &public_doc,
                Vec::new(),
                self.public_methods.clone(),
                self.assoc_types.clone(),
            )
            .to_item_trait()?;
        let public_impl = self.to_impl(
            self.builder(
                public_ident,
                &public_vis,
                &self.impl_generics,
                &self.impl_attributes,
                &public_doc,
                Vec::new(),
                self.public_methods.clone(),
                self.assoc_types.clone(),
            )
            .to_item_impl()?,
        );

        let mut private_items: Vec<Item> = Vec::new();
        if !self.private_methods.is_empty() {
            let (_, type_generics, _) = self.generics.split_for_impl();
            let supertrait: TypeParamBound = parse_quote!(#public_ident #type_generics);

            let private_trait = self
                .builder(
                    &private_ident,
                    &private_vis,
                    &self.generics,
                    &self.trait_attributes,
                    &private_doc,
                    vec![supertrait],
                    self.private_methods.clone(),
                    Vec::new(),
                )
                .to_item_trait()?;
            let private_impl = self.to_impl(
                self.builder(
                    &private_ident,
                    &private_vis,
                    &self.impl_generics,
                    &self.impl_attributes,
                    &private_doc,
                    Vec::new(),
                    self.private_methods.clone(),
                    Vec::new(),
                )
                .to_item_impl()?,
            );

            private_items.push(private_trait.into());
            private_items.push(private_impl.into());
        }

        let mut builder_items: Vec<Item> = Vec::new();
        for step in &self.builder_steps {
            builder_items.extend(self.to_builder_step_items(step)?);
        }

        // A `parse_quote!` takes an inner attribute, as `//!`, only behind the opening brace.
        let (inner_attrs, outer_attrs): (Vec<_>, Vec<_>) = self
            .mod_attrs
            .iter()
            .partition(|attr| matches!(attr.style, AttrStyle::Inner(_)));
        let uses = &self.uses;
        let inner_module = self.to_inner_module();
        let type_items = &self.type_items;
        let vis = &self.vis;
        let allow =
            (!matches!(vis, Visibility::Public(_))).then(|| quote!(#[allow(unused_imports)]));

        Ok(vec![
            parse_quote! {
                #(#outer_attrs)*
                mod #mod_ident {
                    #(#inner_attrs)*
                    #(#uses)*
                    #inner_module
                    #(#type_items)*
                    #public_trait
                    #public_impl
                    #(#private_items)*
                    #(#builder_items)*
                }
            },
            parse_quote! {
                #allow
                #vis use #mod_ident::*;
            },
        ])
    }

    /// The module inside the author's that holds the inner items. It is `pub`, so that an impl by
    /// hand can name `transfers_types::Amount`, and hidden, so that rustdoc shows the alias alone.
    /// Its `use super::*` brings in the names that the author's module has, private imports too.
    fn to_inner_module(&self) -> Option<Item> {
        if self.inner_items.is_empty() {
            return None;
        }

        let ident = &self.names.inner_module;
        let inner_items = &self.inner_items;
        Some(parse_quote! {
            #[doc(hidden)]
            pub mod #ident {
                #[allow(unused_imports)]
                use super::*;
                #(#inner_items)*
            }
        })
    }

    /// One builder step's trait and impl, with the public trait as the source. The step calls the
    /// function through the public trait, and a module type in its signature, or in the imports,
    /// parameters, and predicates that it repeats, names that trait, as
    /// `<Self as Transfers>::Amount`. When one of these other than the return type names a module
    /// type, or a record step's record is one, the step's trait takes the public trait as a
    /// supertrait, which declares the type.
    fn to_builder_step_items(&self, step: &ModuleBuilderStep) -> syn::Result<Vec<Item>> {
        let public_ident = &self.ident;
        let type_generics = self.impl_generics.split_for_impl().1;
        let module_trait: Type = parse_internal!(#public_ident #type_generics);

        let mut source_sig = step.source_sig.clone();
        let qualify = || RewriteModuleTypes::in_step_signatures(&self.names, &module_trait);

        let mut use_type = self.trait_attributes.use_type.clone();
        let mut generics = without_defaults(self.generics.clone());
        let mut in_attributes = qualify();
        in_attributes.visit_imports_mut(&mut use_type);
        in_attributes.visit_generics_mut(&mut generics);
        let mut extend_where = self.trait_attributes.extend_where.clone();
        for predicate in &mut extend_where {
            in_attributes.visit_where_predicate_mut(predicate);
        }

        // The step's trait declares `Self::Output` in place of the return type, so its signature
        // keeps only the arguments' module types. A record step's marker names the record, so a
        // module type there also needs the supertrait. A field step's marker names only the tag.
        let mut in_arguments = qualify();
        for input in source_sig.inputs.iter_mut() {
            in_arguments.visit_fn_arg_mut(input);
        }

        let mut in_return = qualify();
        in_return.visit_return_type_mut(&mut source_sig.output);

        let record_is_module_type =
            in_return.rewritten && matches!(step.builder.target, BuilderTarget::Record);
        let names_module_type =
            in_arguments.rewritten || in_attributes.rewritten || record_is_module_type;

        let supertraits: Vec<TypeParamBound> = if names_module_type {
            vec![parse_internal!(#module_trait)]
        } else {
            Vec::new()
        };

        let mut passthrough_attrs = self.shared_attrs.clone();
        passthrough_attrs.extend(step.cfg_attrs.iter().cloned());

        to_builder_items(&BuilderStepSource {
            builder: &step.builder,
            source_sig: &source_sig,
            source_trait: module_trait.clone(),
            generics: &generics,
            vis: &parse_quote!(pub),
            use_type: &use_type,
            extend_where: &extend_where,
            passthrough_attrs,
            supertraits,
        })
    }

    /// The private trait's name, as `__TransfersPrivate`.
    pub fn private_ident(&self) -> Ident {
        private_trait_ident(&self.ident)
    }

    /// The builder of one trait or one impl.
    #[allow(clippy::too_many_arguments)]
    fn builder<'a>(
        &'a self,
        ident: &'a Ident,
        vis: &'a Visibility,
        generics: &'a Generics,
        attributes: &'a FunctionAttributes,
        doc: &str,
        supertraits: Vec<TypeParamBound>,
        methods: Vec<LoweredMethod>,
        assoc_types: Vec<AssocType>,
    ) -> BlanketTraitBuilder<'a> {
        let mut trait_attrs = self.shared_attrs.clone();
        trait_attrs.push(parse_quote!(#[doc = #doc]));

        BlanketTraitBuilder {
            ident,
            vis,
            generics,
            attributes,
            trait_attrs,
            impl_attrs: self.shared_attrs.clone(),
            supertraits,
            methods,
            assoc_types,
            error_bounds: &self.error_bounds,
            log_bounds: &self.log_bounds,
            implicit_bounds: &self.implicit_bounds,
            extra_predicates: self.bounds_predicates.clone(),
        }
    }

    /// The impl with each projection `Self::Amount` in its predicates, such as an implicit
    /// argument's `HasField` bound, and in the parameters of its associated types rewritten to the
    /// type's alias over `Self`, which keeps the impl from depending on itself (`E0275`).
    fn to_impl(&self, mut item_impl: ItemImpl) -> ItemImpl {
        let mut rewrite = RewriteModuleTypes::in_lowered_impl_bounds(&self.names);

        if let Some(where_clause) = &mut item_impl.generics.where_clause {
            rewrite.visit_where_clause_mut(where_clause);
        }
        for item in &mut item_impl.items {
            if let ImplItem::Type(assoc_type) = item {
                rewrite.visit_generics_mut(&mut assoc_type.generics);
            }
        }

        item_impl
    }
}
