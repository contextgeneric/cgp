use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Comma, Plus};
use syn::{Type, TypeParamBound};

use crate::types::attributes::to_source_error_bounds;

/// TODO: doc
#[derive(Default, Clone)]
pub struct HandleErrorAttribute {
    /// TODO: doc
    pub source_errors: Punctuated<Type, Comma>,
}

impl HandleErrorAttribute {
    /// TODO: doc
    pub fn to_bounds(&self) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
        let bounds = to_source_error_bounds(self.source_errors.iter())?;

        Ok(bounds)
    }
}

impl Parse for HandleErrorAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let source_errors = Punctuated::parse_terminated(input)?;

        Ok(Self { source_errors })
    }
}
