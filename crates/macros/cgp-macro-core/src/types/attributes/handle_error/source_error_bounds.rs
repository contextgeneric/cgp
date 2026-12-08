use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{Type, TypeParamBound};

use crate::exports::CanRaiseError;
use crate::parse_internal;

/// The `CanRaiseError` bound of each source error type, in the given order.
pub fn to_source_error_bounds<'a>(
    source_errors: impl Iterator<Item = &'a Type>,
) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
    let mut bounds = Punctuated::default();

    for source_error in source_errors {
        let bound = parse_internal! {
            #CanRaiseError<#source_error>
        };

        bounds.push(bound);
    }

    Ok(bounds)
}
