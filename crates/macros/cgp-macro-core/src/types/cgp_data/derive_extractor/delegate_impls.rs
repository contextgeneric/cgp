use syn::{ItemEnum, ItemImpl, Type};

use crate::parse_internal;
use crate::types::cgp_data::derive_forwarding_impls;

/// Derives the impls that forward an enum's wiring to one of its extractors.
///
/// `extractor_enum` is the extractor that [`derive_extractor_enum`] or
/// [`derive_extractor_enum_ref`] built for `context_enum`, so the impls take its generics as
/// they are, including the borrowed extractor's `'__a__` and `__R__`, which a variantless enum's
/// extractor lacks.
///
/// Postcondition: the impls of [`derive_forwarding_impls`] for the extractor's name and
/// generics, forwarding to `context_enum` with its own generics.
///
/// [`derive_extractor_enum`]: crate::types::cgp_data::derive_extractor_enum
/// [`derive_extractor_enum_ref`]: crate::types::cgp_data::derive_extractor_enum_ref
pub fn derive_extractor_delegate_impls(
    context_enum: &ItemEnum,
    extractor_enum: &ItemEnum,
) -> syn::Result<Vec<ItemImpl>> {
    let context_ident = &context_enum.ident;
    let context_generics = context_enum.generics.split_for_impl().1;
    let context_type: Type = parse_internal!(#context_ident #context_generics);

    derive_forwarding_impls(
        &extractor_enum.generics,
        &extractor_enum.ident,
        &context_type,
        context_ident.span(),
    )
}
