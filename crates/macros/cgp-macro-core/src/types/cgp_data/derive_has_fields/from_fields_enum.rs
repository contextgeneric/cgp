use quote::quote;
use syn::{ItemEnum, ItemImpl};

use crate::exports::{Either, FromFields, HasFields};
use crate::functions::parse_internal;
use crate::types::shape::Payload;

/// Derives the `FromFields` impl for an enum.
pub fn derive_from_fields_for_enum(item_enum: &ItemEnum) -> syn::Result<ItemImpl> {
    let enum_name = &item_enum.ident;
    let (impl_generics, type_generics, where_clause) = item_enum.generics.split_for_impl();

    let mut match_expr = quote! {
        match __rest__ {}
    };

    for variant in item_enum.variants.iter().rev() {
        let variant_ident = &variant.ident;

        let payload = Payload::of_variant(&variant.fields);
        let product_arg = payload.to_pattern();
        let product_constructor_args = payload.to_constructor(&variant.fields);

        match_expr = quote! {
            match __rest__ {
                #Either::Left( __field__ ) => {
                    let #product_arg = __field__.value;
                    Self:: #variant_ident #product_constructor_args
                }
                #Either::Right(__rest__) => {
                    #match_expr
                }
            }
        }
    }

    let item_impl = quote! {
        impl #impl_generics
            #FromFields for #enum_name #type_generics
        #where_clause
        {
            fn from_fields(
                __rest__: <Self as #HasFields>::Fields,
            ) -> Self {
                #match_expr
            }
        }
    };

    parse_internal(item_impl)
}
