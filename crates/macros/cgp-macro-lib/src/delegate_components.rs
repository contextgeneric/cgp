use cgp_macro_core::types::delegate_component::{DelegateTable, ValidateAttributes};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse2;

/// Expands `delegate_components!`, which `cgp-macro` exports and documents.
pub fn delegate_components(body: TokenStream) -> syn::Result<TokenStream> {
    let table: DelegateTable = parse2(body.clone())?;

    // `delegate_components!` supports no attribute on its keys, and only a doc comment on a `new`
    // table, so reject the others instead of silently parsing and discarding them.
    table.validate_attributes()?;

    let evaluated_table = table.eval()?;

    Ok(evaluated_table.to_token_stream())
}
