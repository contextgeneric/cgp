use proc_macro2::Span;
use syn::{Generics, Ident, ItemImpl, ItemStruct, Type};

use crate::exports::{DelegateComponent, IsProviderFor, MapType};
use crate::functions::override_item_span;
use crate::parse_internal;
use crate::types::cgp_data::index_to_generic_ident;

/// Derives the impls that forward a record's wiring to its partial record.
///
/// Postcondition: two impls for `builder_ident` with the record's generics and one `MapType`
/// marker per field, as the builder struct takes them: a `DelegateComponent` impl for every
/// component whose `Delegate` is the record itself, and an `IsProviderFor` impl that holds
/// whenever the record is a provider for the same component, context, and parameters.
pub fn derive_delegate_impls(
    context_struct: &ItemStruct,
    builder_ident: &Ident,
) -> syn::Result<Vec<ItemImpl>> {
    let mut builder_generics = context_struct.generics.clone();

    for (index, _) in context_struct.fields.iter().enumerate() {
        let marker = index_to_generic_ident(index);

        builder_generics.params.push(parse_internal! {
            #marker: #MapType
        });
    }

    let context_ident = &context_struct.ident;
    let context_generics = context_struct.generics.split_for_impl().1;
    let context_type: Type = parse_internal!(#context_ident #context_generics);

    derive_forwarding_impls(
        &builder_generics,
        builder_ident,
        &context_type,
        context_ident.span(),
    )
}

/// Derives the `DelegateComponent` and `IsProviderFor` impls that make the partial type
/// `partial_ident` with the generics `partial_generics` forward every component to
/// `context_type`.
///
/// Postcondition: the `DelegateComponent` impl sets `type Delegate` to `context_type` for every
/// `__Component__`, and the `IsProviderFor` impl requires
/// `context_type: IsProviderFor<__Component__, __Context__, __Params__>`; both keep the partial
/// type's own parameters and `where` clause, and every token takes `span`.
pub fn derive_forwarding_impls(
    partial_generics: &Generics,
    partial_ident: &Ident,
    context_type: &Type,
    span: Span,
) -> syn::Result<Vec<ItemImpl>> {
    let partial_type_generics = partial_generics.split_for_impl().1;
    let partial_type: Type = parse_internal!(#partial_ident #partial_type_generics);

    let mut delegate_generics = partial_generics.clone();
    delegate_generics
        .params
        .push(parse_internal!(__Component__));
    let (impl_generics, _, where_clause) = delegate_generics.split_for_impl();

    let delegate_impl: ItemImpl = parse_internal! {
        impl #impl_generics #DelegateComponent<__Component__> for #partial_type #where_clause {
            type Delegate = #context_type;
        }
    };

    let mut provider_generics = partial_generics.clone();
    provider_generics
        .params
        .push(parse_internal!(__Component__));
    provider_generics.params.push(parse_internal!(__Context__));
    provider_generics
        .params
        .push(parse_internal!(__Params__: ?Sized));
    provider_generics
        .make_where_clause()
        .predicates
        .push(parse_internal! {
            #context_type: #IsProviderFor<__Component__, __Context__, __Params__>
        });
    let (impl_generics, _, where_clause) = provider_generics.split_for_impl();

    let provider_impl: ItemImpl = parse_internal! {
        impl #impl_generics #IsProviderFor<__Component__, __Context__, __Params__>
            for #partial_type
        #where_clause
        {}
    };

    // Key the error span on the type name the user wrote, not the whole
    // derive. See cgp-knowledge-base/cgp/implementation/README.md#spans.
    Ok(vec![
        override_item_span(span, &delegate_impl)?,
        override_item_span(span, &provider_impl)?,
    ])
}
