use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Fields, Type, Variant};

use super::{Entry, Payload, cons_expr, cons_type, either_type};
use crate::exports::Field;
use crate::functions::parse_internal;
use crate::types::field::Symbol;

/// The `Fields` type of a struct. `reference` stands before the type of each field: it is empty for
/// the owned shape, and `&'a` for the borrowed one.
pub fn struct_shape(fields: &Fields, reference: &TokenStream) -> syn::Result<Type> {
    parse_internal(Payload::of_struct(fields).to_type(reference))
}

/// The `Fields` type of an enum, with `reference` as in [`struct_shape`].
pub fn enum_shape(
    variants: &Punctuated<Variant, Comma>,
    reference: &TokenStream,
) -> syn::Result<Type> {
    parse_internal(either_type(variants.iter().map(|variant| {
        let tag = Symbol::from_ident(variant.ident.clone());
        let payload = Payload::of_variant(&variant.fields).to_type(reference);

        quote!(#Field< #tag, #payload >)
    })))
}

impl Payload {
    /// The type of the payload in a shape, with `reference` as in [`struct_shape`].
    pub fn to_type(&self, reference: &TokenStream) -> TokenStream {
        match self {
            Self::Bare(Entry { ty, .. }) => quote!(#reference #ty),
            Self::List(entries) => cons_type(
                entries
                    .iter()
                    .map(|Entry { tag, ty, .. }| quote!(#Field< #tag, #reference #ty >)),
            ),
        }
    }

    /// The value of the payload in a shape, from the value that `read` gives for each field.
    pub fn to_value(&self, read: impl Fn(&Entry) -> TokenStream) -> TokenStream {
        match self {
            Self::Bare(entry) => read(entry),
            Self::List(entries) => cons_expr(entries.iter().map(|entry| {
                let value = read(entry);

                quote!(::core::convert::Into::into(#value))
            })),
        }
    }
}
