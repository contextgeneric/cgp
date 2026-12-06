use syn::TypeParamBound;

use crate::exports::{ArgumentsWithContext, CanRaiseError};
use crate::functions::parse_internal;

/// TODO: doc
pub fn raise_args_with_context_bound() -> syn::Result<TypeParamBound> {
    let bound = parse_internal! {
        for<'__b__> #CanRaiseError<#ArgumentsWithContext<'__b__, Self>>
    };

    Ok(bound)
}
