use cgp_macro_core::types::cgp_module::ItemCgpModule;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, ItemMod, parse2};

/// Turn an inline module into one trait with a single blanket implementation, whose methods are
/// the module's functions and whose associated types are its public types.
///
/// See [`cgp_module`](https://contextgeneric.dev/docs/reference/macros/cgp_module).
pub fn cgp_module(attr: TokenStream, body: TokenStream) -> syn::Result<TokenStream> {
    let item_mod: ItemMod = parse2(body)?;

    let ident: Option<Ident> = parse2(attr)?;

    let item_cgp_module = ItemCgpModule { ident, item_mod };

    let items = item_cgp_module.preprocess()?.to_items()?;

    Ok(quote! {
        #( #items )*
    })
}
