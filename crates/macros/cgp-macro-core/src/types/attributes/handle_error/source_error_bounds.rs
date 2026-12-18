use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{Type, TypeParamBound};

use crate::visitors::raise_bound;

/// The raise bound of each source error type, in the given order: `CanRaiseErrorWithContext` for
/// a function with a receiver, and `CanRaiseError` for one without.
pub fn to_source_error_bounds<'a>(
    has_receiver: bool,
    source_errors: impl Iterator<Item = &'a Type>,
) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
    source_errors
        .map(|source_error| raise_bound(has_receiver, source_error))
        .collect()
}
