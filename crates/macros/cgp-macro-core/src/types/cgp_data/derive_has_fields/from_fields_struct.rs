use syn::{ItemImpl, ItemStruct};

use crate::exports::FromFields;
use crate::parse_internal;
use crate::types::shape::Payload;

/// Derives the `FromFields` impl for a struct.
pub fn derive_from_fields_for_struct(item_struct: &ItemStruct) -> syn::Result<ItemImpl> {
    let struct_name = &item_struct.ident;
    let (impl_generics, type_generics, where_clause) = item_struct.generics.split_for_impl();

    let payload = Payload::of_struct(&item_struct.fields);
    let fields_arg = payload.to_pattern();
    let constructor_args = payload.to_constructor(&item_struct.fields);

    let item_impl: ItemImpl = parse_internal! {
        impl #impl_generics
            #FromFields for #struct_name #type_generics
        #where_clause
        {
            fn from_fields(
                #fields_arg: Self::Fields,
            ) -> Self {
                Self #constructor_args
            }
        }
    };

    Ok(item_impl)
}
