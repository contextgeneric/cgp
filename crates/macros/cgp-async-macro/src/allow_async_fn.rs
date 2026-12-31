use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ItemTrait, parse_quote};

/// Allow the lint `async_fn_in_trait` on a trait, and return any other item as it is.
///
/// Other macros copy `#[async_trait]` onto the impls that they generate beside a trait, so an
/// `impl` passes through.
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
