use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ItemMod, parse2};

use crate::keywords::CgpModule;
use crate::types::AttributeMacroSnapshot;

/// Snapshots the expansion of `cgp_module`.
pub fn snapshot_cgp_module(body: TokenStream) -> syn::Result<TokenStream> {
    let item: AttributeMacroSnapshot<CgpModule, ItemMod> = parse2(body)?;

    let output = cgp_macro_lib::cgp_module(item.attr, item.body.to_token_stream())?;

    item.snapshot.wrap_output(output)
}
