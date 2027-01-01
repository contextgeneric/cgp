use cgp_macro_core::types::cgp_data::ItemCgpRecord;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse2;

/// Expands `#[derive(CgpRecord)]`, which `cgp-macro` exports and documents.
pub fn derive_cgp_record(body: TokenStream) -> syn::Result<TokenStream> {
    let record: ItemCgpRecord = parse2(body)?;

    let items = record.to_items()?;

    Ok(quote! {
        #( #items )*
    })
}
