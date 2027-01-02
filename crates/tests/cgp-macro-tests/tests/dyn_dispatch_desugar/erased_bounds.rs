//! How the bounds of a trait are divided when its dispatched parameter becomes `Self`.

use cgp_macro_core::types::dispatch::{erase_dispatched_param, without_relaxed_bounds};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::punctuated::Punctuated;
use syn::{Generics, ItemTrait, TypeParamBound, WherePredicate};

use super::{ident, parse};

fn text(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string()
}

fn generics_of(tokens: TokenStream) -> Generics {
    parse::<ItemTrait>(tokens).generics
}

fn predicates_of(generics: &Generics) -> Vec<String> {
    generics
        .where_clause
        .iter()
        .flat_map(|clause| clause.predicates.iter().map(text))
        .collect()
}

fn predicates(expected: &[TokenStream]) -> Vec<String> {
    expected
        .iter()
        .map(|predicate| text(parse::<WherePredicate>(predicate.clone())))
        .collect()
}

/// Checks the parameters, the supertraits, and the predicates of the trait `tokens` without `V`.
fn check_erased(
    tokens: TokenStream,
    params: TokenStream,
    supertraits: &[TokenStream],
    kept: &[TokenStream],
) {
    let erased = erase_dispatched_param(&generics_of(tokens.clone()), &ident("V"));

    let supertraits: Punctuated<TypeParamBound, syn::Token![+]> = supertraits
        .iter()
        .map(|bound| parse::<TypeParamBound>(bound.clone()))
        .collect();

    assert_eq!(
        text(&erased.generics.params),
        text(params),
        "parameters of `{tokens}`"
    );
    assert_eq!(
        text(&erased.supertraits),
        text(supertraits),
        "supertraits of `{tokens}`"
    );
    assert_eq!(
        predicates_of(&erased.generics),
        predicates(kept),
        "predicates of `{tokens}`"
    );
}

// Property: the postcondition of `erase_dispatched_param`.
// Relies on: `undispatched_part`, whose own test has every class of predicate on another type.
// Inputs: bounds on the dispatched `V` in the parameter list and in the `where` clause, one of them
//   relaxed and one that names `V`, beside predicates on two other types that each have a bound
//   with `V` and one without.
#[test]
fn moves_the_bounds_of_the_dispatched_type_and_keeps_the_others() {
    check_erased(
        quote! {
            trait Tr<C, V: ?Sized + Debug, P: Debug + PartialEq<V>>
            where
                C: HasErrorType + CanMeasure<V>,
                V: PartialEq<V>,
            {}
        },
        quote!(C, P),
        &[quote!(Debug), quote!(PartialEq<Self>)],
        &[quote!(P: Debug), quote!(C: HasErrorType)],
    );
}

// Property: the postcondition of `erase_dispatched_param` on the predicates that are in neither
//   part: one on a type built from `V`, and a higher-ranked one on `V`. A higher-ranked bound on
//   `V` itself is a supertrait.
// Inputs: one of each, beside a lifetime parameter and a bound of `V` by it, and a const parameter.
#[test]
fn leaves_out_a_predicate_that_only_an_impl_can_state() {
    check_erased(
        quote! {
            trait Tr<'a, C, V: 'a + for<'b> Reads<'b>, const N: usize>
            where
                V::Item: Clone,
                Vec<V>: Clone,
                for<'b> V: Writes<'b>,
            {}
        },
        quote!('a, C, const N: usize),
        &[quote!('a), quote!(for<'b> Reads<'b>)],
        &[],
    );
}

// Property: for all generics, `without_relaxed_bounds` states every bound but a `?Sized` on the
//   named parameter.
// Inputs: a `?Sized` beside another bound in the parameter list, alone in the `where` clause, and
//   on another parameter.
#[test]
fn drops_the_relaxed_bounds_of_one_parameter() {
    let generics = without_relaxed_bounds(
        &generics_of(quote! {
            trait Tr<V: ?Sized + Debug, P: ?Sized> where V: ?Sized, V: Clone {}
        }),
        &ident("V"),
    );

    assert_eq!(text(&generics.params), text(quote!(V, P)));
    assert_eq!(
        predicates_of(&generics),
        predicates(&[quote!(V: Debug), quote!(P: ?Sized), quote!(V: Clone)])
    );
}
