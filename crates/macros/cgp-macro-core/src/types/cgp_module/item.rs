use std::collections::BTreeSet;

use quote::ToTokens;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, GenericArgument, GenericParam, Generics, Ident, ItemFn, ItemMod, Type,
    TypeParamBound, Visibility, WherePredicate, parse_quote,
};

use crate::functions::extract_and_parse_implicit_args;
use crate::names::pascal_case_ident;
use crate::types::attributes::{BuilderAttribute, FunctionAttributes, add_error_import};
use crate::types::blanket_trait::{AssocType, LoweredMethod};
use crate::types::cgp_module::{
    CONTEXT_MENTION, ModuleAttributes, ModuleBuilderStep, ModuleItems, ModuleTypeItem,
    ModuleTypeNames, PreprocessedItemCgpModule, ReservedNames, RewriteModuleTypes,
    capture_module_generics, collect_type_mentions, context_alias, infer_module_type_params,
    inner_item, module_type_in_impls, parse_type_bounds, plain_item,
    reject_conflicting_implicit_fields, reject_implicit_method_generics, reject_item_attributes,
    reject_module_builder_attributes, reject_name_collisions, reject_public_lifetimes,
    reject_restricted_visibility, without_defaults,
};
use crate::types::implicits::{ImplicitBound, ImplicitRead};
use crate::visitors::{QualifiedSelf, desugar_log_handlers};

/// The parsed `#[cgp_module]` input.
pub struct ItemCgpModule {
    /// The trait name from the attribute, if given.
    pub ident: Option<Ident>,
    /// The annotated module.
    pub item_mod: ItemMod,
}

impl ItemCgpModule {
    /// Sorts the module's items, parses its attributes, resolves the trait name, rejects the input
    /// the design excludes, emits the module types, and lowers the functions to methods.
    ///
    /// Postcondition: `Err` with the first failing check's message when the module is rejected;
    /// otherwise each function is lowered once, into the public methods when it is `pub` and into
    /// the private ones otherwise, and the implicit, error, and log bounds of all functions are
    /// joined, with each error and log bound kept once.
    pub fn preprocess(&self) -> syn::Result<PreprocessedItemCgpModule> {
        let items = ModuleItems::sort(&self.item_mod)?;

        let mod_ident = self.item_mod.ident.clone();
        let ident = match &self.ident {
            Some(ident) => ident.clone(),
            None => pascal_case_ident(
                &mod_ident,
                "name the trait in the attribute, as `#[cgp_module(Name)]`",
            )?,
        };

        let mut attributes = ModuleAttributes::parse(self.item_mod.attrs.clone())?;
        reject_module_builder_attributes(
            attributes.function.builder.as_ref(),
            &attributes.function.use_builder,
            attributes.function.finalize.as_ref(),
        )?;
        if attributes.function.handle_error.is_some() {
            add_error_import(&mut attributes.function.use_type)?;
        }

        reject_restricted_visibility(&items)?;
        reject_item_attributes(&items)?;
        reject_public_lifetimes(&items)?;

        let module_generics = attributes.generic_idents();
        let module_lifetimes = attributes.generic_lifetimes();
        reject_name_collisions(
            &items,
            &ReservedNames {
                trait_ident: &ident,
                use_type: &attributes.function.use_type,
                module_generics: &module_generics,
                module_lifetimes: &module_lifetimes,
            },
        )?;

        let mut implicit_bounds = Vec::new();
        for item_fn in &items.functions {
            let mut inputs = item_fn.sig.inputs.clone();
            let implicit_args = extract_and_parse_implicit_args(&mut inputs)?;

            reject_implicit_method_generics(&item_fn.sig.generics, &implicit_args.fields)?;
            implicit_bounds.extend(implicit_args.bounds()?);
        }
        reject_conflicting_implicit_fields(&implicit_bounds)?;

        let names = module_type_names(&mod_ident, &items.types, &attributes);
        let trait_attributes =
            complete_attributes(&attributes, RewriteModuleTypes::in_functions(&names));
        let attributes =
            complete_attributes(&attributes, RewriteModuleTypes::in_impl_bounds(&names));

        let context_specs = attributes
            .function
            .use_type
            .resolved_specs_for(&parse_quote!(Context))?;

        let mut inner_items = Vec::new();
        let mut type_items = Vec::new();
        let mut assoc_types = Vec::new();
        let mut bounds_predicates = Vec::new();

        for item in &items.types {
            inner_items.extend(inner_item(item, &names));
            type_items.extend(plain_item(item, &names));
            type_items.extend(context_alias(item, &context_specs, &names).map(Into::into));

            if item.is_public() {
                let (assoc_type, predicate) = assoc_type(item, &names)?;
                assoc_types.push(assoc_type);
                bounds_predicates.extend(predicate);
            }
        }

        let mut lowered = LoweredFunctions::default();
        for item_fn in &items.functions {
            lowered.lower(item_fn, &attributes.function, &names)?;
        }

        let (shared_attrs, mod_attrs): (Vec<_>, Vec<_>) = attributes
            .function
            .raw_attributes
            .iter()
            .cloned()
            .partition(|attr| attr.path().is_ident("async_trait"));

        let generics = to_generics(&trait_attributes.generics);
        let impl_generics = without_defaults(to_generics(&attributes.generics));

        Ok(PreprocessedItemCgpModule {
            ident,
            mod_ident,
            vis: self.item_mod.vis.clone(),
            mod_attrs,
            shared_attrs,
            trait_attributes: trait_attributes.function,
            impl_attributes: attributes.function,
            generics,
            impl_generics,
            uses: items.uses,
            inner_items,
            type_items,
            assoc_types,
            bounds_predicates,
            public_methods: lowered.public_methods,
            private_methods: lowered.private_methods,
            implicit_bounds: lowered.implicit_bounds,
            error_bounds: lowered.error_bounds,
            log_bounds: lowered.log_bounds,
            builder_steps: lowered.builder_steps,
            names,
        })
    }
}

/// The names of the types of the module `module`, with the parameters inferred from what each one
/// mentions: `Self`, the imported aliases, and the type and const `#[generics]` parameters, whose
/// capture follows; the module's lifetimes reach every type through `ModuleTypeNames::new`.
fn module_type_names(
    module: &Ident,
    types: &[ModuleTypeItem],
    attributes: &ModuleAttributes,
) -> ModuleTypeNames {
    let aliases = attributes
        .function
        .use_type
        .attributes
        .iter()
        .flat_map(|spec| &spec.type_idents)
        .map(|type_ident| type_ident.alias_ident().clone());
    let type_generics = attributes.generic_idents();
    let context = Ident::new(CONTEXT_MENTION, proc_macro2::Span::call_site());
    let order: Vec<Ident> = core::iter::once(context)
        .chain(aliases)
        .chain(type_generics.iter().cloned())
        .collect();

    let params: BTreeSet<Ident> = order.iter().cloned().collect();
    let module_types: BTreeSet<Ident> = types.iter().map(|item| item.ident().clone()).collect();

    let mentions: Vec<_> = types
        .iter()
        .filter_map(|item| collect_type_mentions(&item.to_item(), &params, &module_types))
        .collect();

    let inferred =
        capture_module_generics(infer_module_type_params(&mentions, &order), &type_generics);

    ModuleTypeNames::new(module, types, &inferred, &attributes.generics)
}

/// The module's attributes with each module type in them as `rewrite` writes it: `Self::Amount` for
/// the traits, as in the functions' signatures, and `Amount<Self>` for the impls. A projection in
/// an impl's bounds would make the impl depend on itself (`E0275`).
///
/// Postcondition: no attribute names a module type with parameters bare.
fn complete_attributes(
    attributes: &ModuleAttributes,
    mut rewrite: RewriteModuleTypes,
) -> ModuleAttributes {
    let mut attributes = attributes.clone();
    let function = &mut attributes.function;

    for bound in function.extend.iter_mut().chain(&mut function.uses) {
        rewrite.visit_type_param_bound_mut(bound);
    }
    for predicate in &mut function.extend_where {
        rewrite.visit_where_predicate_mut(predicate);
    }
    if let Some(handle_error) = &mut function.handle_error {
        for source_error in &mut handle_error.source_errors {
            rewrite.visit_type_mut(source_error);
        }
    }

    for provider in &mut function.use_provider.attributes {
        rewrite.visit_type_mut(&mut provider.provider_type);
        for bound in &mut provider.bounds {
            rewrite.visit_type_param_bound_mut(bound);
        }
    }

    for param in function
        .impl_generics
        .iter_mut()
        .chain(&mut attributes.generics)
    {
        rewrite.visit_generic_param_mut(param);
    }

    rewrite.visit_imports_mut(&mut function.use_type);

    attributes
}

/// `<params>`, or no generics when `params` is empty.
fn to_generics(params: &[GenericParam]) -> Generics {
    if params.is_empty() {
        Generics::default()
    } else {
        parse_quote!(<#(#params),*>)
    }
}

/// A `pub` module type's associated type, with its value on the impls, and its `#[bounds]`
/// predicate over that value, when it has bounds and no type parameters of its own.
///
/// Postcondition: a module type in the bounds and in the generics is `Self::Amount`, as in the
/// functions' signatures. A consumer that does not open the type knows it by that name alone. In
/// the predicate, a module type is `Amount<Self>`.
fn assoc_type(
    item: &ModuleTypeItem,
    names: &ModuleTypeNames,
) -> syn::Result<(AssocType, Option<WherePredicate>)> {
    let ident = item.ident().clone();
    let mut generics = item.generics().clone();

    let own_args: Vec<GenericArgument> = generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Type(param) => {
                let ident = &param.ident;
                Some(parse_quote!(#ident))
            }
            GenericParam::Const(param) => {
                let ident = &param.ident;
                Some(parse_quote!(#ident))
            }
            GenericParam::Lifetime(_) => None,
        })
        .collect();
    let has_own_params = !own_args.is_empty();

    let value: Type = module_type_in_impls(names, &ident, own_args);

    let mut bounds = parse_type_bounds(item.attrs())?.unwrap_or_default();
    let mut impl_bounds = bounds.clone();
    let mut in_trait = RewriteModuleTypes::in_functions(names);
    let mut in_impls = RewriteModuleTypes::in_impl_bounds(names);
    in_trait.visit_generics_mut(&mut generics);
    for bound in &mut bounds {
        in_trait.visit_type_param_bound_mut(bound);
    }
    for bound in &mut impl_bounds {
        in_impls.visit_type_param_bound_mut(bound);
    }
    let predicate =
        (!bounds.is_empty() && !has_own_params).then(|| parse_quote!(#value: #impl_bounds));

    let mut attrs: Vec<Attribute> = item
        .attrs()
        .iter()
        .filter(|attr| attr.path().is_ident("doc") || attr.path().is_ident("cfg"))
        .cloned()
        .collect();
    if !attrs.iter().any(|attr| attr.path().is_ident("doc")) {
        let doc = format!("The `{ident}` type.");
        attrs.push(parse_quote!(#[doc = #doc]));
    }

    let assoc_type = AssocType {
        attrs,
        ident,
        generics,
        bounds,
        value,
    };

    Ok((assoc_type, predicate))
}

/// The module's functions, lowered to methods, with what their impls need.
#[derive(Default)]
struct LoweredFunctions {
    public_methods: Vec<LoweredMethod>,
    private_methods: Vec<LoweredMethod>,
    implicit_bounds: Vec<ImplicitBound>,
    error_bounds: Vec<TypeParamBound>,
    log_bounds: Vec<TypeParamBound>,
    builder_steps: Vec<ModuleBuilderStep>,
}

impl LoweredFunctions {
    /// Lowers one function as `#[cgp_fn]` lowers its function, after rewriting its module types,
    /// so an implicit argument of a module type reads `Self::Amount` in its `let` binding.
    fn lower(
        &mut self,
        item_fn: &ItemFn,
        attributes: &FunctionAttributes,
        names: &ModuleTypeNames,
    ) -> syn::Result<()> {
        let mut item_fn = item_fn.clone();
        let builder = take_builder_attribute(&mut item_fn.attrs)?;
        RewriteModuleTypes::in_functions(names).visit_item_fn_mut(&mut item_fn);

        let mut implicit_args = extract_and_parse_implicit_args(&mut item_fn.sig.inputs)?;
        for arg in &mut implicit_args.fields {
            // The getter stood in the attribute's tokens, which the rewrite above does not read.
            if let ImplicitRead::Value(getter) | ImplicitRead::Borrow(getter) = &mut arg.field.read
            {
                RewriteModuleTypes::in_impl_bounds(names).visit_type_mut(getter);
            }
        }
        implicit_args.prepend_to_block(&mut item_fn.block)?;
        self.implicit_bounds.extend(implicit_args.bounds()?);

        if let Some(builder) = builder {
            self.builder_steps.push(ModuleBuilderStep {
                builder,
                source_sig: item_fn.sig.clone(),
                cfg_attrs: item_fn
                    .attrs
                    .iter()
                    .filter(|attr| attr.path().is_ident("cfg"))
                    .cloned()
                    .collect(),
            });
        }

        let receiver = item_fn.sig.receiver().cloned();

        // `#[handle_log]` is lowered first, so `#[handle_error]` then rewrites the magic methods
        // in the log calls, as `#[cgp_fn]` orders them.
        if attributes.handle_log.is_some() {
            let bounds = desugar_log_handlers(
                &QualifiedSelf::SelfType,
                receiver.as_ref(),
                &mut item_fn.block,
            )?;
            push_unique(&mut self.log_bounds, bounds);
        }

        if let Some(handle_error) = &attributes.handle_error {
            let bounds = handle_error.desugar_body(
                &QualifiedSelf::SelfType,
                receiver.as_ref(),
                &mut item_fn.block,
            )?;
            push_unique(&mut self.error_bounds, bounds);
        }

        let fn_ident = &item_fn.sig.ident;
        let mut trait_attrs: Vec<Attribute> = item_fn
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc") || attr.path().is_ident("cfg"))
            .cloned()
            .collect();
        if !trait_attrs.iter().any(|attr| attr.path().is_ident("doc")) {
            let doc = format!("The `{fn_ident}` operation.");
            trait_attrs.push(parse_quote!(#[doc = #doc]));
        }
        let impl_attrs = item_fn
            .attrs
            .iter()
            .filter(|attr| !attr.path().is_ident("doc"))
            .cloned()
            .collect();

        let method = LoweredMethod {
            trait_attrs,
            impl_attrs,
            sig: item_fn.sig,
            block: *item_fn.block,
        };

        if matches!(item_fn.vis, Visibility::Public(_)) {
            self.public_methods.push(method);
        } else {
            self.private_methods.push(method);
        }

        Ok(())
    }
}

/// Takes the `#[builder]` attribute out of a module function's attributes, so it reaches neither
/// the method nor rustc, and parses it.
///
/// Postcondition: `attrs` holds no `#[builder]` afterwards; `Ok(None)` when it held none, and
/// `Err` when it held two or the one it held does not parse.
fn take_builder_attribute(attrs: &mut Vec<Attribute>) -> syn::Result<Option<BuilderAttribute>> {
    let (builders, rest): (Vec<Attribute>, Vec<Attribute>) = core::mem::take(attrs)
        .into_iter()
        .partition(|attr| attr.path().is_ident("builder"));
    *attrs = rest;

    match builders.as_slice() {
        [] => Ok(None),
        [attribute] => BuilderAttribute::parse_attribute(attribute).map(Some),
        [_, second, ..] => Err(syn::Error::new_spanned(
            second,
            "a function takes one `#[builder]`, which names one builder step",
        )),
    }
}

/// Appends each bound of `bounds` that `all` lacks, compared by its tokens.
fn push_unique(all: &mut Vec<TypeParamBound>, bounds: Vec<TypeParamBound>) {
    for bound in bounds {
        let tokens = bound.to_token_stream().to_string();
        if !all
            .iter()
            .any(|existing| existing.to_token_stream().to_string() == tokens)
        {
            all.push(bound);
        }
    }
}
