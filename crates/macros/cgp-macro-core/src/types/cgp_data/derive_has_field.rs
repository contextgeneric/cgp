use syn::{ItemImpl, ItemStruct};

use crate::exports::{HasField, HasFieldMut};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::shape::{Entry, field_entries};

/// Derives the `HasField` impls for a struct.
pub fn derive_has_field_impls_from_struct(item_struct: &ItemStruct) -> syn::Result<Vec<ItemImpl>> {
    let struct_ident = &item_struct.ident;

    let (impl_generics, ty_generics, where_clause) = item_struct.generics.split_for_impl();

    let mut item_impls = Vec::new();

    for entry in field_entries(&item_struct.fields) {
        let Entry {
            tag,
            ty,
            member,
            span,
            ..
        } = entry;

        let has_field_impl: ItemImpl = parse_internal! {
            impl #impl_generics #HasField< #tag >
                for #struct_ident #ty_generics
            #where_clause
            {
                type Value = #ty;

                fn get_field(
                    &self,
                    key: ::core::marker::PhantomData< #tag >,
                ) -> &Self::Value
                {
                    &self. #member
                }
            }
        };

        let has_field_mut_impl: ItemImpl = parse_internal! {
            impl #impl_generics #HasFieldMut< #tag >
                for #struct_ident #ty_generics
            #where_clause
            {
                fn get_field_mut(
                    &mut self,
                    key: ::core::marker::PhantomData< #tag >,
                ) -> &mut Self::Value
                {
                    &mut self. #member
                }
            }
        };

        // Aim a compiler error on either generated impl — a coherence conflict (`E0119`) with a
        // hand-written `HasField` impl for the same tag, say — at the field the user wrote rather
        // than at the whole `#[derive(HasField)]`, which is where the impl's `call_site`-spanned
        // `impl`/`{ … }` boundary would otherwise put the caret. See
        // cgp-knowledge-base/cgp/implementation/README.md#spans.
        item_impls.push(override_item_span(span, &has_field_impl)?);
        item_impls.push(override_item_span(span, &has_field_mut_impl)?);
    }

    Ok(item_impls)
}
