//! The forwarding impls keep the partial type's parameters and `where` clause, and name the data
//! type itself as the `Delegate`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/derive_cgp_data.md.

use cgp_macro_core::types::cgp_data::{
    derive_delegate_impls, derive_extractor_delegate_impls, derive_extractor_enum,
    derive_extractor_enum_ref,
};
use quote::ToTokens;
use syn::{Ident, ItemEnum, ItemImpl, ItemStruct, parse_quote};

/// The parts of a forwarding impl that its postcondition names, without whitespace.
struct ImplParts {
    params: String,
    self_ty: String,
    delegate: String,
    where_clause: String,
}

fn compact(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string().replace(' ', "")
}

fn parts(item_impl: &ItemImpl) -> ImplParts {
    let delegate = item_impl.items.iter().map(compact).collect::<String>();

    ImplParts {
        params: compact(&item_impl.generics.params),
        self_ty: compact(&item_impl.self_ty),
        delegate,
        where_clause: compact(&item_impl.generics.where_clause),
    }
}

/// Checks the two impls against the postcondition of `derive_forwarding_impls`, for a partial
/// type written `partial_ty` with the parameters `params`, the `where` predicates `predicates`,
/// and the data type `context_ty`, each written without whitespace.
fn check_forwarding(
    impls: &[ItemImpl],
    params: &str,
    partial_ty: &str,
    predicates: &str,
    context_ty: &str,
) {
    assert_eq!(
        impls.len(),
        2,
        "one DelegateComponent impl and one IsProviderFor impl"
    );

    let delegate = parts(&impls[0]);
    let separator = if params.is_empty() { "" } else { "," };

    assert_eq!(
        compact(&impls[0].trait_.as_ref().unwrap().1),
        "::cgp::macro_prelude::DelegateComponent<__Component__>",
    );
    assert_eq!(delegate.params, format!("{params}{separator}__Component__"));
    assert_eq!(delegate.self_ty, partial_ty);
    assert_eq!(delegate.delegate, format!("typeDelegate={context_ty};"));
    assert_eq!(
        delegate.where_clause,
        if predicates.is_empty() {
            String::new()
        } else {
            format!("where{predicates}")
        },
    );

    let provider = parts(&impls[1]);
    let forward = format!(
        "{context_ty}:::cgp::macro_prelude::IsProviderFor<__Component__,__Context__,__Params__>"
    );
    let all_predicates = if predicates.is_empty() {
        forward
    } else {
        format!("{predicates},{forward}")
    };

    assert_eq!(
        compact(&impls[1].trait_.as_ref().unwrap().1),
        "::cgp::macro_prelude::IsProviderFor<__Component__,__Context__,__Params__>",
    );
    assert_eq!(
        provider.params,
        format!("{params}{separator}__Component__,__Context__,__Params__:?Sized"),
    );
    assert_eq!(provider.self_ty, partial_ty);
    assert_eq!(provider.delegate, "");
    assert_eq!(provider.where_clause, format!("where{all_predicates}"));
}

fn builder_ident(name: &str) -> Ident {
    Ident::new(&format!("__Partial{name}"), proc_macro2::Span::call_site())
}

// Property: the postcondition of derive_delegate_impls, for a plain record.
#[test]
fn plain_record_forwards_with_one_marker_per_field() {
    let record: ItemStruct = parse_quote! {
        pub struct App { pub name: String, pub count: u32 }
    };

    check_forwarding(
        &derive_delegate_impls(&record, &builder_ident("App")).unwrap(),
        "__F0__:::cgp::macro_prelude::MapType,__F1__:::cgp::macro_prelude::MapType",
        "__PartialApp<__F0__,__F1__>",
        "",
        "App",
    );
}

// Property: the postcondition of derive_delegate_impls, for a generic record with a `where`
//   clause: the record's parameters come before the markers, and its predicates stay.
#[test]
fn generic_record_keeps_its_parameters_and_where_clause() {
    let record: ItemStruct = parse_quote! {
        pub struct Pair<T> where T: Clone { pub first: T, pub second: T }
    };

    check_forwarding(
        &derive_delegate_impls(&record, &builder_ident("Pair")).unwrap(),
        "T,__F0__:::cgp::macro_prelude::MapType,__F1__:::cgp::macro_prelude::MapType",
        "__PartialPair<T,__F0__,__F1__>",
        "T:Clone",
        "Pair<T>",
    );
}

// Property: the postcondition of derive_delegate_impls, for a record with a lifetime, which
//   both the partial record and the record take.
#[test]
fn borrowed_record_keeps_its_lifetime() {
    let record: ItemStruct = parse_quote! {
        pub struct Borrowed<'a> { pub name: &'a str }
    };

    check_forwarding(
        &derive_delegate_impls(&record, &builder_ident("Borrowed")).unwrap(),
        "'a,__F0__:::cgp::macro_prelude::MapType",
        "__PartialBorrowed<'a,__F0__>",
        "",
        "Borrowed<'a>",
    );
}

// Property: the postcondition of derive_extractor_delegate_impls, for both extractors of an
//   enum: the borrowed extractor's `'__a__` and `__R__` come first, before its markers.
#[test]
fn enum_extractors_forward_with_their_own_parameters() {
    let item_enum: ItemEnum = parse_quote! {
        pub enum Shape { Circle(u32), Square(u32) }
    };

    let owned = derive_extractor_enum(&item_enum, &builder_ident("Shape")).unwrap();
    check_forwarding(
        &derive_extractor_delegate_impls(&item_enum, &owned).unwrap(),
        "__F0__:::cgp::macro_prelude::MapType,__F1__:::cgp::macro_prelude::MapType",
        "__PartialShape<__F0__,__F1__>",
        "",
        "Shape",
    );

    let borrowed = derive_extractor_enum_ref(
        &item_enum,
        &Ident::new("__PartialRefShape", proc_macro2::Span::call_site()),
    )
    .unwrap();
    check_forwarding(
        &derive_extractor_delegate_impls(&item_enum, &borrowed).unwrap(),
        "'__a__,__R__:::cgp::macro_prelude::MapTypeRef,\
         __F0__:::cgp::macro_prelude::MapType,__F1__:::cgp::macro_prelude::MapType",
        "__PartialRefShape<'__a__,__R__,__F0__,__F1__>",
        "",
        "Shape",
    );
}

// Concern: a variantless enum's borrowed extractor has no `'__a__` or `__R__`, so impls that
//   assumed them would name parameters the extractor lacks.
// Handled: the impls take the extractor's own generics, which the variantless case leaves empty.
// Property: the postcondition of derive_extractor_delegate_impls, for a variantless enum.
#[test]
fn variantless_enum_extractors_forward_without_parameters() {
    let item_enum: ItemEnum = parse_quote! {
        pub enum Never {}
    };

    let borrowed = derive_extractor_enum_ref(
        &item_enum,
        &Ident::new("__PartialRefNever", proc_macro2::Span::call_site()),
    )
    .unwrap();
    check_forwarding(
        &derive_extractor_delegate_impls(&item_enum, &borrowed).unwrap(),
        "",
        "__PartialRefNever",
        "",
        "Never",
    );
}

// Property: `#[derive(BuildField)]` and `#[derive(ExtractField)]` alone emit no forwarding impl, so
//   only the record and variant derives make a partial type use the data type's wiring.
// Reaches: each entry point expands a valid struct or enum, so its output is the derive's whole
//   expansion.
#[test]
fn build_field_and_extract_field_alone_do_not_forward() {
    let builder = cgp_macro_lib::derive_build_field(quote::quote! {
        pub struct App { pub name: String }
    })
    .unwrap()
    .to_string();
    let extractor = cgp_macro_lib::derive_extract_field(quote::quote! {
        pub enum Shape { Circle(u32) }
    })
    .unwrap()
    .to_string();

    for (derive, output) in [("BuildField", builder), ("ExtractField", extractor)] {
        assert!(
            !output.contains("DelegateComponent") && !output.contains("IsProviderFor"),
            "`#[derive({derive})]` emits a forwarding impl:\n{output}",
        );
    }
}
