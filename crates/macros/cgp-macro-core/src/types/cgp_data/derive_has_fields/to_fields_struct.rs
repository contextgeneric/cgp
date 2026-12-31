use quote::quote;
use syn::{ItemImpl, ItemStruct};

use crate::exports::ToFields;
use crate::parse_internal;
use crate::types::shape::{Entry, Payload};

/// Derives the `ToFields` impl for a struct.
pub fn derive_to_fields_for_struct(item_struct: &ItemStruct) -> syn::Result<ItemImpl> {
    let struct_name = &item_struct.ident;
    let (impl_generics, type_generics, where_clause) = item_struct.generics.split_for_impl();

    let constructor = Payload::of_struct(&item_struct.fields)
        .to_value(|Entry { member, .. }| quote!(self.#member));

    let item_impl = parse_internal! {
        impl #impl_generics
            #ToFields for #struct_name #type_generics
        #where_clause
        {
            fn to_fields(
                self,
            ) -> Self::Fields {
                #constructor
            }
        }
    };

    Ok(item_impl)
}
