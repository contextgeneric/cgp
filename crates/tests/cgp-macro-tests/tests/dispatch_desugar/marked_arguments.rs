//! The record of a marked argument: its position among the method's inputs, its
//! form, and the type parameter it names, for every form, position, and receiver.

use cgp_macro_core::types::dispatch::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchTarget,
};
use proc_macro2::{Delimiter, Group, TokenStream};
use quote::{ToTokens, quote};
use syn::Lifetime;

use super::{extract, ident};

// Property: for all receivers r (none, `&self`, `&mut self`, `self`), argument lists with the
//   marker at index i among the arguments after r, and marked types `T`, `&T`, `&'a T`, `&mut T`,
//   and `&'a mut T`, `extract_dispatch` records `Argument(i)` without a receiver and
//   `Argument(i + 1)` with one, the matching form, and the target `TypeParam(T)`.
// Inputs: the small domain of receivers, marker indices 0 to 2, and forms, checked whole; the
//   other arguments are `u8`, so only the marked one names `T`.
// Concern: the walk reads the position in the provider trait, whose context argument takes the
//   receiver's place, so a position that skipped the receiver would name the wrong argument.
// Handled: `extract_dispatch` counts the receiver.
#[test]
fn records_the_position_form_and_parameter_of_each_marked_argument() {
    let lifetime_a: Lifetime = syn::parse_quote!('a);
    let forms = [
        (quote!(T), DispatchForm::Owned),
        (quote!(&T), DispatchForm::Ref(None)),
        (quote!(&'a T), DispatchForm::Ref(Some(lifetime_a.clone()))),
        (quote!(&mut T), DispatchForm::Mut(None)),
        (
            quote!(&'a mut T),
            DispatchForm::Mut(Some(lifetime_a.clone())),
        ),
    ];
    let receivers = [
        (quote!(), 0),
        (quote!(&self,), 1),
        (quote!(&mut self,), 1),
        (quote!(self,), 1),
    ];

    for (receiver, first_argument) in &receivers {
        for (marked_type, form) in &forms {
            for index in 0..3 {
                let arguments = (0..3).map(|i| {
                    if i == index {
                        quote!(#[dispatch] value: #marked_type)
                    } else {
                        let name = ident(&format!("other_{i}"));
                        quote!(#name: u8)
                    }
                });
                let tokens = quote! {
                    pub trait CanEncode<T> {
                        fn encode<'a>(#receiver #(#arguments),*) -> u8;
                    }
                };

                let (_, records) = extract(tokens.clone(), &[]);

                assert_eq!(
                    records.methods,
                    vec![DispatchMethodRecord {
                        ident: ident("encode"),
                        position: DispatchPosition::Argument(first_argument + index),
                        form: form.clone(),
                    }],
                    "the record of `{tokens}`"
                );
                assert_eq!(records.target, DispatchTarget::TypeParam(ident("T")));
            }
        }
    }
}

// Property: for all traits with several type parameters and several methods, each marking an
//   argument of the same parameter `P` at its own position, the records list every method in
//   the trait's order with its own position, the target is `TypeParam(P)` whatever `P`'s
//   position among the parameters, and `imported_types` is empty under argument dispatch.
#[test]
fn records_every_method_in_order_for_a_later_type_parameter() {
    let (_, records) = extract(
        quote! {
            pub trait CanSummarize<Code, T> {
                type Summary;

                fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;

                fn weight(&self, scale: u32, #[dispatch] value: &T) -> u32;
            }
        },
        &["Error"],
    );

    let positions: Vec<_> = records
        .methods
        .iter()
        .map(|method| (method.ident.to_string(), method.position.clone()))
        .collect();

    assert_eq!(
        positions,
        vec![
            ("summarize".to_owned(), DispatchPosition::Argument(1)),
            ("weight".to_owned(), DispatchPosition::Argument(2)),
        ]
    );
    assert_eq!(records.target, DispatchTarget::TypeParam(ident("T")));
    assert_eq!(records.associated_types, vec![ident("Summary")]);
    assert!(
        records.imported_types.is_empty(),
        "argument dispatch records no imported types"
    );
}

// Property: the postcondition of `classify_argument`: for all marked types `t` of the forms `T`,
//   `&T`, and `&mut T`, wrapping `t`, or the `T` inside its reference, in an invisible group or in
//   parentheses records the same form and target as `t` itself.
// Inputs: each form with a group around the whole type and, for the references, a group or
//   parentheses around `T` alone, the places a `macro_rules!` `$t:ty` fragment or the user can
//   put one.
// Concern: a `$t:ty` fragment arrives as `Type::Group`, so a check that matched `&T`'s syntax
//   without reading through the group would reject a macro-declared component.
// Handled: `classify_argument` reads through invisible groups as through parentheses.
#[test]
fn reads_a_marked_type_through_groups_and_parentheses() {
    let group = |tokens: TokenStream| Group::new(Delimiter::None, tokens);
    let inner = group(quote!(T));
    let cases = [
        (quote!(#inner), DispatchForm::Owned),
        (
            group(quote!(&T)).into_token_stream(),
            DispatchForm::Ref(None),
        ),
        (quote!(&#inner), DispatchForm::Ref(None)),
        (
            group(quote!(&mut T)).into_token_stream(),
            DispatchForm::Mut(None),
        ),
        (quote!(&mut #inner), DispatchForm::Mut(None)),
        (quote!(&(T)), DispatchForm::Ref(None)),
        (quote!(&mut (T)), DispatchForm::Mut(None)),
    ];

    for (marked_type, form) in cases {
        let tokens = quote! {
            pub trait CanEncode<T> {
                fn encode(&self, #[dispatch] value: #marked_type) -> u8;
            }
        };

        let (_, records) = extract(tokens.clone(), &[]);

        assert_eq!(
            records.methods,
            vec![DispatchMethodRecord {
                ident: ident("encode"),
                position: DispatchPosition::Argument(1),
                form,
            }],
            "for `{tokens}`"
        );
        assert_eq!(
            records.target,
            DispatchTarget::TypeParam(ident("T")),
            "for `{tokens}`"
        );
    }
}
