use syn::Type;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;

use crate::functions::parse_internal;
use crate::types::shape::cons_type;

/// The parsed `Product!` list.
pub struct ProductType {
    /// The entries.
    pub types: Punctuated<Type, Comma>,
}

impl ProductType {
    /// Expands the list into nested `Cons` types.
    pub fn eval(&self) -> syn::Result<Type> {
        parse_internal(cons_type(&self.types))
    }
}

impl Parse for ProductType {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let types = Punctuated::parse_terminated(input)?;

        Ok(Self { types })
    }
}
