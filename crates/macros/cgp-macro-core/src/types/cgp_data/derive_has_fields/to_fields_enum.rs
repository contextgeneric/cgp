use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{ItemEnum, ItemImpl, Variant};

use crate::exports::{Either, HasFields, ToFields};
use crate::functions::parse_internal;
use crate::types::shape::{Entry, Payload};

/// Derives the `ToFields` impl for an enum.
pub fn derive_to_fields_for_enum(item_enum: &ItemEnum) -> syn::Result<ItemImpl> {
    let enum_name = &item_enum.ident;
    let (impl_generics, type_generics, where_clause) = item_enum.generics.split_for_impl();

    let match_arms = derive_to_fields_match_arms(&item_enum.variants);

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
pub fn derive_to_fields_match_arms(variants: &Punctuated<Variant, Comma>) -> TokenStream {
    let mut match_arms = quote! {};
    let mut inject_prefix: Box<dyn Fn(TokenStream) -> TokenStream> =
        Box::new(|inner: TokenStream| quote! { #inner });

    for variant in variants.iter() {
        let variant_ident = &variant.ident;

        let payload = Payload::of_variant(&variant.fields);
        let constructor = payload.to_value(|Entry { binding, .. }| quote!(#binding));
        let variant_args =
            payload.with_members(&variant.fields, |Entry { binding, .. }| quote!(#binding));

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

    match_arms
}
