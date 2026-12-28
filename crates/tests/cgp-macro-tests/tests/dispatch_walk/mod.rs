pub mod bound_substitution;
pub mod component_specs;
pub mod dispatched_type_uses;
pub mod plain_trait_items;
pub mod receiver_records;
pub mod validation_wording;
pub mod walk_lifetimes;
pub mod walk_names;

use proc_macro2::TokenStream;
use syn::{Ident, ItemTrait};

/// Parses `tokens` as a trait.
pub fn parse_trait(tokens: TokenStream) -> ItemTrait {
    syn::parse2(tokens.clone()).unwrap_or_else(|error| panic!("parsing `{tokens}` failed: {error}"))
}

/// An identifier at the call site.
pub fn ident(name: &str) -> Ident {
    Ident::new(name, proc_macro2::Span::call_site())
}
