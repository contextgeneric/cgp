use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::Type;
use syn::token::Mut;

use crate::exports::{HasField, HasFieldMut, OptionAsRef};
use crate::types::getter::FieldMode;

/// The `HasField` or `HasFieldMut` bound a field read requires.
///
/// A bound that lends part of the field, as `Value: AsRef<[T]>` does, names a type that the
/// compiler knows only by the context and the tag. Lending from `&Context` needs that type to
/// outlive the borrow, which holds for a concrete tag. An impl over a generic tag has to bound the
/// tag by `'static`, and never the field, which may hold a borrow.
pub struct HasFieldBound {
    /// The field's type.
    pub field_type: Type,
    /// The `mut` of a mutable read.
    pub field_mut: Option<Mut>,
    /// How the field is read.
    pub field_mode: FieldMode,
    /// The field's tag type.
    pub tag_type: Type,
}

impl ToTokens for HasFieldBound {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self {
            field_type,
            field_mut,
            field_mode,
            tag_type,
        } = self;

        let output = if field_mut.is_none() {
            if let FieldMode::Slice = field_mode {
                quote! {
                    #HasField< #tag_type, Value: ::core::convert::AsRef< [ #field_type ] > >
                }
            } else if let FieldMode::OptionStr = field_mode {
                if field_type.to_token_stream().to_string() == "str" {
                    quote! {
                        #HasField< #tag_type, Value: #OptionAsRef< str > >
                    }
                } else {
                    quote! {
                        #HasField< #tag_type, Value = #field_type >
                    }
                }
            } else if let FieldMode::Str = field_mode {
                if field_type.to_token_stream().to_string() == "str" {
                    // An `#[implicit]` argument borrows any `AsRef<str>` field, so a
                    // `String`, a `Cow<str>`, or a `Box<str>` field all work.
                    quote! {
                        #HasField< #tag_type, Value: ::core::convert::AsRef< str > >
                    }
                } else {
                    // A getter keeps the field type itself, because its bound is also
                    // used by the `WithProvider` adapter.
                    quote! {
                        #HasField< #tag_type, Value = #field_type >
                    }
                }
            } else {
                quote! {
                    #HasField< #tag_type, Value = #field_type >
                }
            }
        } else if let FieldMode::Str = field_mode {
            if field_type.to_token_stream().to_string() == "str" {
                quote! {
                    #HasFieldMut< #tag_type, Value: ::core::convert::AsMut< str > >
                }
            } else {
                quote! {
                    #HasFieldMut< #tag_type, Value = #field_type >
                }
            }
        } else if let FieldMode::Slice = field_mode {
            // A mutable slice reads through `.as_mut()`, so the field's value must
            // implement `AsMut<[T]>` — the mutable mirror of the shared slice's
            // `AsRef<[T]>` bound.
            quote! {
                #HasFieldMut< #tag_type, Value: ::core::convert::AsMut< [ #field_type ] > >
            }
        } else {
            quote! {
                #HasFieldMut< #tag_type, Value = #field_type >
            }
        };

        tokens.extend(output);
    }
}
