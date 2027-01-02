pub mod dyn_signatures;
pub mod erased_bounds;
pub mod marked_arguments;

use proc_macro2::{Span, TokenStream};
use syn::parse::Parse;
use syn::{Ident, parse2};

/// Parses `tokens` as a `T`.
pub fn parse<T: Parse>(tokens: TokenStream) -> T {
    parse2(tokens.clone()).unwrap_or_else(|error| panic!("parsing `{tokens}` failed: {error}"))
}

/// An identifier at the call site.
pub fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
}
