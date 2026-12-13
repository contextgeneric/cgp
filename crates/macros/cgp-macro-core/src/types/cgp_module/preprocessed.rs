use quote::quote;
use syn::{
    Attribute, Generics, Ident, Item, ItemImpl, ItemUse, TypeParamBound, Visibility,
    WherePredicate, parse_quote,
};

use crate::types::attributes::FunctionAttributes;
use crate::types::blanket_trait::{AssocType, BlanketTraitBuilder, LoweredMethod};
use crate::types::cgp_module::{ModuleTypeNames, rewrite_self_projections};
use crate::types::implicits::ImplicitArgFields;

/// A `#[cgp_module]` module whose items passed the checks, with its module types emitted and its
/// functions lowered to methods.
pub struct PreprocessedItemCgpModule {
    /// The generated trait's name.
    pub ident: Ident,
    /// The module's name.
    pub mod_ident: Ident,
    /// The module's visibility, which the glob re-export takes.
    pub vis: Visibility,
    /// The attributes that stay on the module, such as its doc comment.
    pub mod_attrs: Vec<Attribute>,
    /// The attributes copied onto both traits and both impls, such as `#[async_trait]`.
    pub shared_attrs: Vec<Attribute>,
    /// The companion attributes for the traits, with module types in their trait form.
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
    /// Each module type's hidden item or own item, and its alias, in the module's order.
    pub type_items: Vec<Item>,
    /// The `pub` module types, as associated types of the public trait.
    pub assoc_types: Vec<AssocType>,
    /// The `#[bounds]` predicates, which both impls take last.
    pub bounds_predicates: Vec<WherePredicate>,
    /// The `pub` functions.
    pub public_methods: Vec<LoweredMethod>,
    /// The private functions.
    pub private_methods: Vec<LoweredMethod>,
    /// The implicit arguments of every function, each field once.
    pub implicit_args: ImplicitArgFields,
    /// The `#[handle_error]` bounds of every function, each once.
    pub error_bounds: Vec<TypeParamBound>,
    /// The `#[handle_log]` bounds of every function, each once.
    pub log_bounds: Vec<TypeParamBound>,
    /// The module's types, for the rewrite of the impls' predicates.
    pub names: ModuleTypeNames,
}

impl PreprocessedItemCgpModule {
    /// The private module, with the module types, the traits, and their impls, followed by the
    /// glob re-export under the module's visibility.
    ///
    /// Postcondition: the result is the private module and then the re-export; the module holds the
    /// `use` declarations, the module types, the public trait and its impl, and the private trait
    /// and its impl exactly when the module has private functions; the re-export carries
    /// `#[allow(unused_imports)]` exactly when the module is not `pub`; no impl predicate names a
    /// `pub` module type as `Self::T`.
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

        let mod_attrs = &self.mod_attrs;
        let uses = &self.uses;
        let type_items = &self.type_items;
        let vis = &self.vis;
        let allow =
            (!matches!(vis, Visibility::Public(_))).then(|| quote!(#[allow(unused_imports)]));

        Ok(vec![
            parse_quote! {
                #(#mod_attrs)*
                mod #mod_ident {
                    #(#uses)*
                    #(#type_items)*
                    #public_trait
                    #public_impl
                    #(#private_items)*
                }
            },
            parse_quote! {
                #allow
                #vis use #mod_ident::*;
            },
        ])
    }

    /// The private trait's name, as `__TransfersPrivate`.
    pub fn private_ident(&self) -> Ident {
        Ident::new(&format!("__{}Private", self.ident), self.ident.span())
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
            implicit_args: &self.implicit_args,
            extra_predicates: self.bounds_predicates.clone(),
        }
    }

    /// The impl with each projection `Self::Amount` in its predicates, such as an implicit
    /// argument's `HasField` bound, rewritten to the type's alias over `Self`, which keeps the impl
    /// from depending on itself (`E0275`).
    fn to_impl(&self, mut item_impl: ItemImpl) -> ItemImpl {
        if let Some(where_clause) = &mut item_impl.generics.where_clause {
            for predicate in where_clause.predicates.iter_mut() {
                rewrite_self_projections(predicate, &self.names);
            }
        }

        item_impl
    }
}
