pub mod attributes;
pub mod bounds;
pub mod expansion;
pub mod parsing;
pub mod scope;
pub mod two_attributes;

use cgp_macro_core::visitors::{QualifiedSelf, desugar_log_handlers};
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

    let bounds = desugar_log_handlers(qualified_self, receiver.as_ref(), &mut item_fn.block)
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

/// `CanFilterLog<level>`.
pub fn filter_bound(level: TokenStream) -> String {
    bound_text(quote!(::cgp::macro_prelude::CanFilterLog<#level>))
}

/// `for<'__log> CanLogWithContext<level, LogEvent<'__log>>` with a receiver, or
/// `for<'__log> CanLog<level, LogEvent<'__log>>` without one.
pub fn logger_bound(level: TokenStream, has_receiver: bool) -> String {
    bound_text(if has_receiver {
        quote!(for<'__log> ::cgp::macro_prelude::CanLogWithContext<#level, ::cgp::macro_prelude::LogEvent<'__log>>)
    } else {
        quote!(for<'__log> ::cgp::macro_prelude::CanLog<#level, ::cgp::macro_prelude::LogEvent<'__log>>)
    })
}
