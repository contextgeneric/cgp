pub mod generated_items;
pub mod marked_arguments;
pub mod marked_receivers;
pub mod receiver_items;
pub mod rejection_order;
pub mod stripped_trait;
pub mod walk_lifetime_cases;

use cgp_macro_core::types::attributes::extract_dispatch;
use cgp_macro_core::types::dispatch::{DispatchMacro, DispatchRecords};
use proc_macro2::TokenStream;
use syn::{Ident, ItemTrait};

/// Parses `tokens` as a trait.
pub fn parse_trait(tokens: TokenStream) -> ItemTrait {
    syn::parse2(tokens.clone()).unwrap_or_else(|error| panic!("parsing `{tokens}` failed: {error}"))
}

/// Runs `extract_dispatch` on the trait `tokens` with the `#[use_type]` names `imported`, and
/// panics with the error when it rejects the trait.
pub fn extract(tokens: TokenStream, imported: &[&str]) -> (ItemTrait, DispatchRecords) {
    let imported: Vec<Ident> = imported
        .iter()
        .map(|name| Ident::new(name, proc_macro2::Span::call_site()))
        .collect();

    extract_dispatch(
        &parse_trait(tokens.clone()),
        &imported,
        DispatchMacro::DeriveDispatch,
    )
    .unwrap_or_else(|error| panic!("`{tokens}` was rejected: {error}"))
}

/// An identifier at the call site.
pub fn ident(name: &str) -> Ident {
    Ident::new(name, proc_macro2::Span::call_site())
}
