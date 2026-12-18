//! The trait's bounds on the dispatched type parameter, rewritten for a variant's payload, which
//! the walk's `Either` impl copies.

use cgp_macro_core::types::attributes::dispatched_bounds;
use quote::{ToTokens, quote};
use syn::Type;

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

// Property: a trait whose bounds never mention `T` gives no predicates, including when `T` has
//   no bounds in its parameter list.
#[test]
fn leaves_out_a_trait_without_bounds_on_the_parameter() {
    let actual = rewritten(quote! {
        pub trait CanEncode<T, U: Clone> where U: Send {}
    });

    assert!(actual.is_empty(), "unexpected predicates: {actual:?}");
}
