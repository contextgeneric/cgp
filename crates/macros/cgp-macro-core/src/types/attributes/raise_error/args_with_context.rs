use syn::{Type, TypeParamBound};

use crate::exports::{ArgumentsWithContext, CanRaiseError};
use crate::functions::parse_internal;

pub fn raise_args_with_context_bound(context_type: &Type) -> syn::Result<TypeParamBound> {
    let bound = parse_internal! {
        for<'__b__> #CanRaiseError<#ArgumentsWithContext<'__b__, #context_type>>
    };

    Ok(bound)
}
