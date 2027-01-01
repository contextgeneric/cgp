use cgp_macro_core::types::cgp_builder::ItemCgpBuilder;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, ItemFn, parse2};

/// Expands `#[cgp_builder]`, which `cgp-macro` exports and documents.
pub fn cgp_builder(attr: TokenStream, body: TokenStream) -> syn::Result<TokenStream> {
    let item_fn: ItemFn = parse2(body)?;

    let ident: Option<Ident> = parse2(attr)?;

    let items = ItemCgpBuilder { ident, item_fn }.to_items()?;

    Ok(quote! {
        #( #items )*
    })
}
