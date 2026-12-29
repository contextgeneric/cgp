use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{FieldValue, Ident, ItemImpl, ItemStruct, Type};

use crate::exports::{FinalizeBuild, IsPresent};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::cgp_data::{field_value_expr, to_generic_args};
use crate::types::shape::{Entry, field_entries};

/// Derives the `FinalizeBuild` impl for a builder.
pub fn derive_finalize_build_impl(
    context_struct: &ItemStruct,
    builder_ident: &Ident,
) -> syn::Result<ItemImpl> {
    let context_ident = &context_struct.ident;
    let generics = &context_struct.generics;

    let mut generic_args = to_generic_args(generics)?;

    let mut builder_fields = <Punctuated<FieldValue, Comma>>::new();

    for Entry { member, .. } in field_entries(&context_struct.fields) {
        generic_args.args.push(parse_internal! {
            #IsPresent
        });

        builder_fields.push(field_value_expr(member.clone(), quote! { self. #member })?);
    }

    let (impl_generics, _, where_clause) = generics.split_for_impl();

    let builder_type: Type = parse_internal! {
        #builder_ident #generic_args
    };

    let item_impl = parse_internal! {
        impl #impl_generics #FinalizeBuild for #builder_type
        #where_clause
        {
            fn finalize_build(self) -> Self::Target {
                #context_ident {
                    #builder_fields
                }
            }
        }
    };

    // Key the error span on the struct name the user wrote, not the whole
    // derive. See cgp-knowledge-base/cgp/implementation/README.md#spans.
    override_item_span(context_ident.span(), &item_impl)
}
