use cgp_macro_core::types::cgp_auto_dispatch::ItemCgpAutoDispatch;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, ItemTrait, parse2};

/// Implement a trait for every extensible enum by calling the trait on the held variant's payload.
///
/// See [`cgp_auto_dispatch`](https://contextgeneric.dev/docs/reference/macros/cgp_auto_dispatch).
pub fn cgp_auto_dispatch(attr: TokenStream, body: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(Error::new_spanned(
            attr,
            "`#[cgp_auto_dispatch]` takes no arguments",
        ));
    }

    let item_trait: ItemTrait = parse2(body)?;

    let items = ItemCgpAutoDispatch { item_trait }
        .preprocess()?
        .eval()?
        .to_items();

    Ok(quote! {
        #( #items )*
    })
}
