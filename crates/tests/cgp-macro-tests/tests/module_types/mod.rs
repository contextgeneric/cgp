pub mod inference_matches_reachability;
pub mod inference_orders_generics_after_aliases;
pub mod mentions_by_position;
pub mod mentions_of_generic_module_types;

use std::collections::BTreeSet;

use cgp_macro_core::types::cgp_module::TypeMentions;
use proc_macro2::Span;
use syn::Ident;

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
