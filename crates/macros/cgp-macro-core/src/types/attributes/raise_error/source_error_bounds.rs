use syn::{Type, TypeParamBound};

use crate::exports::CanRaiseError;
use crate::parse_internal;

pub fn to_source_error_bounds(source_errors: &[Type]) -> syn::Result<Vec<TypeParamBound>> {
    let mut bounds = Vec::new();

    for source_error in source_errors {
        let bound = parse_internal! {
            #CanRaiseError<#source_error>
        };

        bounds.push(bound);
    }

    Ok(bounds)
}
