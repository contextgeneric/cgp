use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{ItemFn, parse2};

use crate::keywords::CgpBuilder;
use crate::types::AttributeMacroSnapshot;

/// Snapshots the expansion of `cgp_builder`.
pub fn snapshot_cgp_builder(body: TokenStream) -> syn::Result<TokenStream> {
    let item: AttributeMacroSnapshot<CgpBuilder, ItemFn> = parse2(body)?;

    let output = cgp_macro_lib::cgp_builder(item.attr, item.body.to_token_stream())?;

    item.snapshot.wrap_output(output)
}
