//! The trait's bounds on the dispatched type parameter, rewritten for a variant's payload, which
//! the walk's `Either` impl copies, and the bounds that do not name it, which every walk item
//! states.

use cgp_macro_core::types::dispatch::{DispatchTarget, dispatched_bounds, undispatched_part};
use quote::{ToTokens, quote};
use syn::{Type, WherePredicate};

use super::{ident, parse_trait};

fn rewritten(trait_tokens: proc_macro2::TokenStream) -> Vec<String> {
    let item_trait = parse_trait(trait_tokens);
    let replacement: Type = syn::parse_quote!(__Value__);

    dispatched_bounds(&item_trait.generics, &ident("T"), &replacement)
        .iter()
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect()
}

fn expected(predicates: &[proc_macro2::TokenStream]) -> Vec<String> {
    predicates
        .iter()
        .map(|predicate| {
            let predicate: syn::WherePredicate = syn::parse2(predicate.clone()).unwrap();
            predicate.to_token_stream().to_string()
        })
        .collect()
}

// Property: the postcondition of `dispatched_bounds`: the bounds on `T` in the parameter list,
//   then each `where` predicate that mentions `T` in its bounded type or its bounds, in source
//   order, with every path that starts with `T` rewritten to start with the payload; predicates
//   that do not mention `T` are left out.
// Inputs: a bound in the parameter list, a `where` bound on `T`, a bound on another parameter
//   that names `T`, a projection `T::Item`, a predicate without `T`, and a `T` nested in a
//   generic argument.
#[test]
fn rewrites_every_bound_that_mentions_the_parameter() {
    let actual = rewritten(quote! {
        pub trait CanEncode<T: Clone + Send, U>
        where
            T: core::fmt::Display,
            U: From<Vec<T>>,
            U: core::fmt::Debug,
            T::Item: Copy,
        {
        }
    });

    assert_eq!(
        actual,
        expected(&[
            quote!(__Value__: Clone + Send),
            quote!(__Value__: core::fmt::Display),
            quote!(U: From<Vec<__Value__>>),
            quote!(__Value__::Item: Copy),
        ])
    );
}

// Property: the postcondition of `dispatched_bounds` for `?Sized`: a payload stands in a `Field`,
//   which needs a size, so no predicate for it repeats a `?Sized`, and one that says nothing else
//   is left out.
// Inputs: `?Sized` beside another bound in the parameter list, alone in the `where` clause, and
//   on another parameter whose bounds name `T`.
#[test]
fn leaves_out_each_relaxed_bound() {
    let beside = rewritten(quote! {
        pub trait CanEncode<T: ?Sized + Clone, U> where U: ?Sized + From<T> {}
    });
    assert_eq!(
        beside,
        expected(&[quote!(__Value__: Clone), quote!(U: From<__Value__>)])
    );

    let alone = rewritten(quote! {
        pub trait CanEncode<T> where T: ?Sized {}
    });
    assert!(alone.is_empty(), "unexpected predicates: {alone:?}");
}

// Property: a trait whose bounds never mention `T` gives no predicates, including when `T` has
//   no bounds in its parameter list.
#[test]
fn leaves_out_a_trait_without_bounds_on_the_parameter() {
    let actual = rewritten(quote! {
        pub trait CanEncode<T, U: Clone> where U: Send {}
    });

    assert!(actual.is_empty(), "unexpected predicates: {actual:?}");
}

fn check_undispatched_part(
    predicate: proc_macro2::TokenStream,
    kept: Option<proc_macro2::TokenStream>,
) {
    let parse =
        |tokens: proc_macro2::TokenStream| -> WherePredicate { syn::parse2(tokens).unwrap() };
    let target = DispatchTarget::TypeParam(ident("T"));

    let actual = undispatched_part(&parse(predicate.clone()), &target);

    assert_eq!(
        actual.map(|part| part.to_token_stream().to_string()),
        kept.map(|part| parse(part).to_token_stream().to_string()),
        "the part of `{predicate}` that does not name `T`"
    );
}

// Concern: a predicate holds several bounds, and one that names `T` could take the others with it.
// Handled: the function judges each bound alone.
// Property: the postcondition of `undispatched_part`.
// Inputs: every class of predicate for the dispatched type `T`: bounded type `T`, a type built
//   from `T`, and another type, the last with bounds of which none, one, or every one names `T`;
//   a `?Sized` beside one that does; a higher-ranked predicate; and a lifetime predicate.
#[test]
fn keeps_each_bound_that_does_not_name_the_dispatched_type() {
    let cases = [
        (quote!(T: Clone), None),
        (quote!(Vec<T>: Clone), None),
        (quote!(T::Item: Clone), None),
        (
            quote!(C: HasErrorType + Clone),
            Some(quote!(C: HasErrorType + Clone)),
        ),
        (
            quote!(C: HasErrorType + CanMeasure<T> + Clone),
            Some(quote!(C: HasErrorType + Clone)),
        ),
        (quote!(C: CanMeasure<T>), None),
        (quote!(C: CanMeasure<T> + Into<Vec<T>>), None),
        (quote!(P: ?Sized + PartialEq<T>), Some(quote!(P: ?Sized))),
        (
            quote!(for<'a> P: Fn(&'a u8) + Into<T>),
            Some(quote!(for<'a> P: Fn(&'a u8))),
        ),
        (quote!('a: 'b), Some(quote!('a: 'b))),
    ];

    for (predicate, kept) in cases {
        check_undispatched_part(predicate, kept);
    }
}
