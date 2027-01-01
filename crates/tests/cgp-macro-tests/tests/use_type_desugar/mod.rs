pub mod attributes;
pub mod open_bound;
pub mod open_parse;
pub mod open_rewrite;

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{ItemImpl, WherePredicate, parse2};

/// The impl `impl Consumer for Ctx { fn f(&self) body }` after `#[use_type(specs)]` transforms it.
pub fn transform(specs: TokenStream, body: TokenStream) -> ItemImpl {
    let specs: Punctuated<UseTypeAttribute, Comma> =
        syn::parse::Parser::parse2(Punctuated::parse_terminated, specs.clone())
            .unwrap_or_else(|error| panic!("parsing `{specs}` failed: {error}"));

    let attributes = UseTypeAttributes {
        attributes: specs.into_iter().collect(),
    };

    let mut item_impl: ItemImpl =
        parse2(quote!(impl Consumer for Ctx { fn f(&self) #body })).unwrap();

    attributes
        .transform_item_impl(&mut item_impl)
        .unwrap_or_else(|error| panic!("transforming failed: {error}"));

    item_impl
}

/// The impl's `where` predicates, as token text.
pub fn predicates(item_impl: &ItemImpl) -> Vec<String> {
    item_impl
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| clause.predicates.iter())
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect()
}

/// `tokens` re-printed as a predicate, so expected and actual text share one spacing.
pub fn predicate_text(tokens: TokenStream) -> String {
    parse2::<WherePredicate>(tokens)
        .unwrap()
        .to_token_stream()
        .to_string()
}

/// The body of the impl's one method, as token text.
pub fn body_text(item_impl: &ItemImpl) -> String {
    match &item_impl.items[0] {
        syn::ImplItem::Fn(method) => method.block.to_token_stream().to_string(),
        _ => unreachable!("the impl holds one method"),
    }
}

/// `tokens` re-printed as a block.
pub fn block_text(tokens: TokenStream) -> String {
    parse2::<syn::Block>(tokens)
        .unwrap()
        .to_token_stream()
        .to_string()
}
