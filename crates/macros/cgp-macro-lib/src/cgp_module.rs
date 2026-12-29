use cgp_macro_core::types::cgp_module::ItemCgpModule;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, ItemMod, parse2};

/// Expands `#[cgp_module]`, which `cgp-macro` exports and documents.
pub fn cgp_module(attr: TokenStream, body: TokenStream) -> syn::Result<TokenStream> {
    let item_mod: ItemMod = parse2(body)?;

    let ident: Option<Ident> = parse2(attr)?;

    let item_cgp_module = ItemCgpModule { ident, item_mod };

    let items = item_cgp_module.preprocess()?.to_items()?;

    Ok(quote! {
        #( #items )*
    })
}
