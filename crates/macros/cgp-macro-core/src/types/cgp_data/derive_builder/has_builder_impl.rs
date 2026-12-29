use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{FieldValue, Ident, ItemImpl, ItemStruct};

use crate::exports::{HasBuilder, IsNothing};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::cgp_data::{field_value_expr, to_generic_args};
use crate::types::shape::{Entry, field_entries};

/// Derives the `HasBuilder` impl for a struct.
pub fn derive_has_builder_impl(
    context_struct: &ItemStruct,
    builder_ident: &Ident,
) -> syn::Result<ItemImpl> {
    let (impl_generics, ty_generics, where_clause) = context_struct.generics.split_for_impl();

    let context_ident = &context_struct.ident;

    let mut builder_generics = to_generic_args(&context_struct.generics)?;

    let mut builder_fields = <Punctuated<FieldValue, Comma>>::new();

    for Entry { member, .. } in field_entries(&context_struct.fields) {
        builder_generics.args.push(parse_internal! {
            #IsNothing
        });

        builder_fields.push(field_value_expr(member, quote! { () })?);
    }

    let item_impl = parse_internal! {
        impl #impl_generics #HasBuilder
            for #context_ident #ty_generics
        #where_clause
        {
            type Builder = #builder_ident #builder_generics;

            fn builder() -> Self::Builder {
                #builder_ident {
                    #builder_fields
                }
            }
        }
    };

    // Key the error span on the struct name the user wrote, not the whole
    // derive. See cgp-knowledge-base/cgp/implementation/README.md#spans.
    override_item_span(context_ident.span(), &item_impl)
}
