use syn::Type;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;

/// TODO: doc
pub struct RaiseErrorAttribute {
    /// TODO: doc
    pub source_errors: Punctuated<Type, Comma>,
}

impl Parse for RaiseErrorAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let source_errors = Punctuated::parse_terminated(input)?;

        Ok(Self { source_errors })
    }
}
