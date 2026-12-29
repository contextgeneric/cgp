use syn::Type;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;

use crate::functions::parse_internal;
use crate::types::shape::either_type;

/// The parsed `Sum!` list.
pub struct SumType {
    /// The alternatives.
    pub types: Punctuated<Type, Comma>,
}

impl SumType {
    /// Expands the list into nested `Either` types.
    pub fn eval(&self) -> syn::Result<Type> {
        parse_internal(either_type(&self.types))
    }
}

impl Parse for SumType {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let types = Punctuated::parse_terminated(input)?;

        Ok(Self { types })
    }
}
