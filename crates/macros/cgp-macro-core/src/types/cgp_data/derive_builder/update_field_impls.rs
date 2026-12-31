use quote::quote;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::{FieldValue, GenericArgument, Ident, ItemImpl, ItemStruct, Type};

use crate::exports::{MapType, UpdateField};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::cgp_data::{
    field_to_member, field_to_tag, field_value_expr, index_to_generic_ident, to_generic_args,
};

/// Derives the `UpdateField` impls for a builder.
pub fn derive_update_field_impls(
    context_struct: &ItemStruct,
    builder_ident: &Ident,
) -> syn::Result<Vec<ItemImpl>> {
    let mut item_impls = Vec::new();

    let base_generic_args = to_generic_args(&context_struct.generics)?;

    for (current_index, current_field) in context_struct.fields.iter().enumerate() {
        let value_type = &current_field.ty;

        let mut generics = context_struct.generics.clone();
        let mut source_generic_args = base_generic_args.args.clone();
        let mut output_generic_args = base_generic_args.args.clone();
        let mut builder_fields = <Punctuated<FieldValue, Comma>>::new();

        for (other_index, other_field) in context_struct.fields.iter().enumerate() {
            let field_member = field_to_member(other_index, other_field);

            if other_index != current_index {
                let generic_param_name = index_to_generic_ident(other_index);

                generics.params.push(parse_internal! {
                    #generic_param_name: #MapType
                });

                let generic_arg: GenericArgument = parse_internal! { #generic_param_name };
                source_generic_args.push(generic_arg.clone());
                output_generic_args.push(generic_arg);

                builder_fields.push(field_value_expr(
                    field_member.clone(),
                    quote! { self. #field_member },
                )?);
            } else {
                source_generic_args.push(parse_internal! { __M1__ });
                output_generic_args.push(parse_internal! { __M2__ });

                generics.params.push(parse_internal! {
                    __M1__: #MapType
                });

                generics.params.push(parse_internal! {
                    __M2__: #MapType
                });

                builder_fields.push(field_value_expr(field_member, quote! { __value__ })?);
            }
        }

        let source_type: Type = parse_internal! {
            #builder_ident < #source_generic_args >
        };

        let output_type: Type = parse_internal! {
            #builder_ident < #output_generic_args >
        };

        let tag_type = field_to_tag(current_index, current_field);

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let member = field_to_member(current_index, current_field);

        let item_impl = parse_internal! {
            impl #impl_generics #UpdateField< #tag_type, __M2__ >
                for #source_type
            #where_clause
            {
                type Value = #value_type;

                type Mapper = __M1__;

                type Output = #output_type;

                fn update_field(
                    self,
                    _tag: ::core::marker::PhantomData< #tag_type >,
                    __value__: __M2__::Map<Self::Value>,
                ) -> (__M1__::Map<Self::Value>, Self::Output) {
                    (
                        self. #member,
                        #builder_ident {
                            #builder_fields
                        },
                    )
                }
            }
        };

        // Point an error on this per-field impl at the field the user wrote
        // rather than at the whole derive. See
        // cgp-knowledge-base/cgp/implementation/README.md#spans.
        let field_span = current_field
            .ident
            .as_ref()
            .map_or_else(|| current_field.span(), |ident| ident.span());
        item_impls.push(override_item_span(field_span, &item_impl)?);
    }

    Ok(item_impls)
}
