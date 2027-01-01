use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ItemTrait, parse_quote};

/// Allow the lint `async_fn_in_trait` on a trait, and return any other item as it is.
///
/// Other macros copy `#[async_trait]` onto the impls that they generate beside a trait, so an
/// `impl` passes through.
///
/// The methods stay as they are. A rewrite to `-> impl Future` would turn a default body into an
/// `async move` block, which drops an argument written as `_` before the body runs, and does not
/// coerce a boxed value to the declared return type.
///
/// No snapshot shows the output, since a `snapshot_*!` macro records what the host macro gives
/// before `#[async_trait]` runs. The `async_and_send` target of `cgp-tests` pins the behavior.
pub fn allow_async_fn(item: TokenStream) -> TokenStream {
    match syn::parse2::<ItemTrait>(item.clone()) {
        Ok(mut item_trait) => {
            // The last attribute decides a lint's level, so this one overrides a `#[deny]` or
            // `#[warn]` of the trait's own.
            item_trait
                .attrs
                .push(parse_quote!(#[allow(async_fn_in_trait)]));

            item_trait.to_token_stream()
        }
        Err(_) => item,
    }
}
