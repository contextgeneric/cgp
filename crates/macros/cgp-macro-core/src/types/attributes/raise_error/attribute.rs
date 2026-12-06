use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Comma, Plus};
use syn::{Type, TypeParamBound};

use crate::types::attributes::{raise_args_with_context_bound, to_source_error_bounds};

/// TODO: doc
#[derive(Clone)]
pub struct RaiseErrorAttribute {
    /// TODO: doc
    pub source_errors: Punctuated<Type, Comma>,
}

impl RaiseErrorAttribute {
    /// TODO: doc
    pub fn to_bounds(&self) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
        let mut bounds = to_source_error_bounds(self.source_errors.iter())?;
        bounds.push(raise_args_with_context_bound()?);

        Ok(bounds)
    }
}

impl Parse for RaiseErrorAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let source_errors = Punctuated::parse_terminated(input)?;

        Ok(Self { source_errors })
    }
}
