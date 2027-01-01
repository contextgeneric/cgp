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

/// The entry of a shape that holds `value`. rustc infers its tag from the type of the shape.
///
/// Postcondition: the result does not name a trait, so a bound of the author cannot change it.
pub fn entry_expr(value: TokenStream) -> TokenStream {
    quote!(#Field { value: #value, phantom: ::core::marker::PhantomData })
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
            Self::List(entries) => cons_expr(entries.iter().map(|entry| entry_expr(read(entry)))),
        }
    }

    /// The pattern that takes the payload in a shape apart, into the entries' bindings.
    pub fn to_pattern(&self) -> TokenStream {
        match self {
            Self::Bare(Entry { binding, .. }) => quote!(#binding),
            Self::List(entries) => cons_expr(entries.iter().map(|entry| &entry.binding)),
        }
    }

    /// The author's struct or variant from the bindings of [`to_pattern`](Self::to_pattern), to
    /// stand after its name. A list has each value in a `Field`.
    pub fn to_constructor(&self, fields: &Fields) -> TokenStream {
        self.with_members(fields, |Entry { binding, .. }| match self {
            Self::Bare(_) => quote!(#binding),
            Self::List(_) => quote!(#binding.value),
        })
    }

    /// The members in the delimiters that the author declared them in, each with what `part` gives
    /// for it: a pattern or a constructor.
    ///
    /// Precondition: `self` is the payload of `fields`.
    pub fn with_members(
        &self,
        fields: &Fields,
        part: impl Fn(&Entry) -> TokenStream,
    ) -> TokenStream {
        let parts = self.entries().iter().map(part);

        match fields {
            Fields::Named(_) => {
                let members = self.entries().iter().map(|entry| &entry.member);

                quote!({ #( #members: #parts, )* })
            }
            Fields::Unnamed(_) => quote!(( #( #parts, )* )),
            Fields::Unit => TokenStream::new(),
        }
    }
}
