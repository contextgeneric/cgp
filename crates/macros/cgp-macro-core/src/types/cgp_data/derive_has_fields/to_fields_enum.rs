use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::{Error, Fields, ItemEnum, ItemImpl, Variant};

use crate::exports::{Either, HasFields, ToFields};
use crate::functions::parse_internal;
use crate::types::cgp_data::{FieldLabel, derive_to_fields_constructor};

/// Derives the `ToFields` impl for an enum.
pub fn derive_to_fields_for_enum(item_enum: &ItemEnum) -> syn::Result<ItemImpl> {
    let enum_name = &item_enum.ident;
    let (impl_generics, type_generics, where_clause) = item_enum.generics.split_for_impl();

    let match_arms = derive_to_fields_match_arms(&item_enum.variants)?;

    let item_impl = quote! {
        impl #impl_generics
            #ToFields for #enum_name #type_generics
        #where_clause
        {
            fn to_fields(
                self,
            ) -> <Self as #HasFields>::Fields {
                match self {
                    #match_arms
                }
            }
        }
    };

    parse_internal(item_impl)
}

/// Builds the match arms that turn each variant into its field list.
pub fn derive_to_fields_match_arms(
    variants: &Punctuated<Variant, Comma>,
) -> syn::Result<TokenStream> {
    let mut match_arms = quote! {};
    let mut inject_prefix: Box<dyn Fn(TokenStream) -> TokenStream> =
        Box::new(|inner: TokenStream| quote! { #inner });

    for variant in variants.iter() {
        let variant_ident = &variant.ident;

        let constructor = derive_to_fields_constructor(&variant.fields, |label| match label {
            FieldLabel::Named(label) => quote! {
                ::core::convert::Into::into(#label)
            },
            FieldLabel::Unnamed(label) => {
                let field_name =
                    format_ident!("field_{}", label.base10_digits(), span = label.span());

                quote! {
                    ::core::convert::Into::into(#field_name)
                }
            }
            FieldLabel::None => quote! { field },
        })?;

        let variant_args = extract_variant_args(&variant.fields)?;

        let inject_variant = inject_prefix(quote! {
            #Either::Left( ::core::convert::Into::into(#constructor) )
        });

        inject_prefix = Box::new(move |inner| {
            let outer = inject_prefix(inner);

            quote! {
                #Either::Right( #outer )
            }
        });

        match_arms = quote! {
            #match_arms
            Self :: #variant_ident #variant_args => {
                #inject_variant
            }
        };
    }

    Ok(match_arms)
}

/// Builds the pattern that binds a variant's fields.
pub fn extract_variant_args(fields: &Fields) -> syn::Result<TokenStream> {
    match fields {
        Fields::Named(fields) => {
            let mut args = TokenStream::new();

            for field in fields.named.iter().rev() {
                let field_name = field.ident.as_ref().ok_or_else(|| {
                    Error::new_spanned(field, "expect struct field to contain name identifier")
                })?;

                args = quote! { #field_name , #args };
            }

            Ok(quote! { { #args } })
        }
        Fields::Unnamed(fields) => {
            if fields.unnamed.len() == 1 {
                Ok(quote! { ( field ) })
            } else {
                let mut args = TokenStream::new();

                for (i, field) in fields.unnamed.iter().enumerate().rev() {
                    let field_name = format_ident!("field_{}", i, span = field.span());

                    args = quote! { #field_name , #args };
                }

                Ok(quote! { ( #args ) })
            }
        }
        Fields::Unit => Ok(TokenStream::new()),
    }
}
