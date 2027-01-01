pub mod attributes;
pub mod bound_order;
pub mod desugar_body;
pub mod error_import;
pub mod expansion;
pub mod qualified_self;
pub mod scope;

use cgp_macro_core::visitors::{QualifiedSelf, desugar_error_handlers};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{ItemFn, TypeParamBound, parse2};

/// The rewritten body and the bounds, as token text, of `fn f(receiver) body`.
pub fn desugar(
    qualified_self: &QualifiedSelf,
    receiver: &str,
    body: TokenStream,
) -> (String, Vec<String>) {
    let receiver: TokenStream = receiver.parse().unwrap();
    let mut item_fn: ItemFn = parse2(quote!(fn f(#receiver) #body)).unwrap();
    let receiver = item_fn.sig.receiver().cloned();

    let bounds = desugar_error_handlers(qualified_self, receiver.as_ref(), &mut item_fn.block)
        .unwrap_or_else(|error| panic!("desugaring {body} failed: {error}"));

    let bounds = bounds
        .iter()
        .map(|bound| bound.to_token_stream().to_string())
        .collect();
    (item_fn.block.to_token_stream().to_string(), bounds)
}

/// `tokens` re-printed through `syn`, so expected and actual text share one spacing.
pub fn block_text(tokens: TokenStream) -> String {
    parse2::<syn::Block>(tokens)
        .unwrap()
        .to_token_stream()
        .to_string()
}

/// `tokens` re-printed as a bound.
pub fn bound_text(tokens: TokenStream) -> String {
    parse2::<TypeParamBound>(tokens)
        .unwrap()
        .to_token_stream()
        .to_string()
}

/// The path of `error_trait`, such as `CanRaiseError`, or of its counterpart with a context when
/// the function has a receiver, by the table.
fn error_trait_path(error_trait: &str, has_receiver: bool) -> TokenStream {
    let suffix = if has_receiver { "WithContext" } else { "" };
    format!("::cgp::macro_prelude::{error_trait}{suffix}")
        .parse()
        .unwrap()
}

/// The bound a message needs, raised or wrapped, by the table.
pub fn message_bound(error_trait: &str, has_receiver: bool) -> String {
    let error_trait = error_trait_path(error_trait, has_receiver);
    bound_text(
        quote!(for<'__message> #error_trait<::cgp::macro_prelude::FormattedArguments<'__message>>),
    )
}

/// The bound a raise of `source` needs: `CanRaiseErrorWithContext<source>` with a receiver, and
/// `CanRaiseError<source>` without one.
pub fn raise_bound(source: TokenStream, has_receiver: bool) -> String {
    let error_trait = error_trait_path("CanRaiseError", has_receiver);
    bound_text(quote!(#error_trait<#source>))
}
