use syn::{Ident, ItemImpl, ItemStruct};

use crate::exports::{HasField, IsPresent, MapType};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::cgp_data::{index_to_generic_ident, to_generic_args};
use crate::types::shape::{Entry, field_entries};

/// Derives the `HasField` impls for a builder.
pub fn derive_has_field_impls(
    context_struct: &ItemStruct,
    builder_ident: &Ident,
) -> syn::Result<Vec<ItemImpl>> {
    let mut item_impls = Vec::new();

    let base_generic_args = to_generic_args(&context_struct.generics)?;

    let entries = field_entries(&context_struct.fields);

    for (current_index, current) in entries.iter().enumerate() {
        let Entry {
            tag,
            ty,
            member,
            span,
            ..
        } = current;

        let mut generics = context_struct.generics.clone();
        let mut source_generic_args = base_generic_args.args.clone();

        for other_index in 0..entries.len() {
            if other_index != current_index {
                let generic_param_name = index_to_generic_ident(other_index);

                generics.params.push(parse_internal! {
                    #generic_param_name: #MapType
                });

                source_generic_args.push(parse_internal! {
                    #generic_param_name
                });
            } else {
                source_generic_args.push(parse_internal! {
                    #IsPresent
                });
            }
        }

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let item_impl = parse_internal! {
            impl #impl_generics #HasField< #tag >
                for #builder_ident < #source_generic_args >
            #where_clause
            {
                type Value = #ty;

                fn get_field(&self, tag: ::core::marker::PhantomData< #tag >) -> &Self::Value {
                    &self. #member
                }
            }
        };

        // Point an error on this per-field impl at the field the user wrote
        // rather than at the whole derive. See
        // cgp-knowledge-base/cgp/implementation/README.md#spans.
        item_impls.push(override_item_span(*span, &item_impl)?);
    }

    Ok(item_impls)
}
