use cgp_macro_core::types::keyword::Keyword;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Colon, Comma};
use syn::{LitStr, bracketed};

use crate::keywords::Only;

/// The part of an expansion that a snapshot pins, written `only: ["__CgpDispatch", "UseDispatch"]`:
/// the items whose names start with one of the prefixes, and the impls whose trait or self type
/// does, as [`crate::functions::select_items`] defines them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotView {
    /// The name prefixes, in the order written.
    pub prefixes: Vec<String>,
}

impl Parse for SnapshotView {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let _: Keyword<Only> = input.parse()?;
        let _: Colon = input.parse()?;

        let body;
        bracketed!(body in input);

        let prefixes: Punctuated<LitStr, Comma> = Punctuated::parse_terminated(&body)?;

        Ok(Self {
            prefixes: prefixes.iter().map(LitStr::value).collect(),
        })
    }
}
