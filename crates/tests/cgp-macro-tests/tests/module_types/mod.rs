pub mod capture_takes_every_module_generic;
pub mod context_aliases;
pub mod function_rewrite_by_position;
pub mod generic_aliases_take_their_arguments;
pub mod impl_predicates_name_aliases;
pub mod inference_matches_reachability;
pub mod inference_orders_generics_after_aliases;
pub mod inner_items;
pub mod lifetime_and_const_generics;
pub mod mentions_by_position;
pub mod mentions_of_generic_module_types;
pub mod mentions_of_self;
pub mod module_generics_follow_self;
pub mod nested_items_keep_their_names;
pub mod recursive_aliases_end;
pub mod self_names_the_context;
pub mod self_projections_in_impl_predicates;
pub mod step_signatures_qualify_projections;

use std::collections::{BTreeMap, BTreeSet};

use cgp_macro_core::types::cgp_module::{ModuleTypeItem, ModuleTypeNames, TypeMentions};
use proc_macro2::Span;
use quote::ToTokens;
use syn::{GenericParam, Ident, Item};

/// An identifier with the given name.
pub fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
}

/// A set of identifiers with the given names.
pub fn idents(names: &[&str]) -> BTreeSet<Ident> {
    names.iter().map(|name| ident(name)).collect()
}

/// The mentions of `name`: the parameters `params` and the module types `module_types`.
pub fn mentions(name: &str, params: &[&str], module_types: &[&str]) -> TypeMentions {
    TypeMentions {
        ident: ident(name),
        params: idents(params),
        module_types: idents(module_types),
    }
}

/// The module types of `items` in a module `transfers`, and their names with the parameters
/// `params` gives each, so a rewrite's test fixes the parameters without running the inference.
pub fn module_names(
    items: &[Item],
    params: &[(&str, &[&str])],
) -> (Vec<ModuleTypeItem>, ModuleTypeNames) {
    module_names_with_generics(items, params, &[])
}

/// [`module_names`], for a module whose `#[generics]` parameters are `module_generics`, each
/// written as `#[generics]` declares it, as `T = u8`, `'a`, or `const N: usize`.
pub fn module_names_with_generics(
    items: &[Item],
    params: &[(&str, &[&str])],
    module_generics: &[&str],
) -> (Vec<ModuleTypeItem>, ModuleTypeNames) {
    let types: Vec<ModuleTypeItem> = items
        .iter()
        .map(|item| ModuleTypeItem::from_item(item).expect("a module type"))
        .collect();
    let params: BTreeMap<Ident, Vec<Ident>> = params
        .iter()
        .map(|(name, params)| {
            (
                ident(name),
                params.iter().map(|param| ident(param)).collect(),
            )
        })
        .collect();
    let module_generics: Vec<GenericParam> = module_generics
        .iter()
        .map(|param| syn::parse_str(param).expect("a generic parameter"))
        .collect();
    let names = ModuleTypeNames::new(&ident("transfers"), &types, &params, &module_generics);
    (types, names)
}

/// The token text of `tokens`, so expected and actual compare with one spacing, without a trailing
/// comma before a closing delimiter, which is formatting only: rustfmt adds one to the items it
/// formats inside a `parse_quote!(...)` call.
pub fn text(tokens: impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .replace(" , }", " }")
        .replace(" , )", " )")
        .replace(" , >", " >")
        .replace(" , ]", " ]")
}
