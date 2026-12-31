//! An attribute on a magic method moves to the expression that replaces it, and an attribute on
//! another expression stays where it is.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use cgp_macro_core::visitors::QualifiedSelf;
use proc_macro2::TokenStream;
use quote::quote;

use super::desugar;

/// Checks that attributes written behind the text `before` stand there after the rewrite, once and
/// in their order, and that they change nothing else.
#[track_caller]
fn check_attributes_stay_behind(before: &str, body: impl Fn(TokenStream) -> TokenStream) {
    let attributes = quote!(#[allow(unused)] #[cfg(feature = "strict")]);
    let rewrite = |body| desugar(&QualifiedSelf::SelfType, "&self", body);

    let (plain, plain_bounds) = rewrite(body(quote!()));
    let (attributed, bounds) = rewrite(body(attributes.clone()));

    assert!(plain.contains(before), "`{before}` is in `{plain}`");
    assert_eq!(
        attributed,
        plain.replacen(before, &format!("{before}{attributes} "), 1),
        "the rewrite of `{}`",
        body(attributes)
    );
    assert_eq!(bounds, plain_bounds);
}

// Property: for all magic methods as a statement, a tail, and an element, the rewrite of the call
//   under attributes is the attributes and then the rewrite of the plain call, with its bounds.
// Relies on: `expansion.rs` checks the rewrite of the plain call against the table.
// Concern: the visitor replaces the call by a new expression, so the attributes were lost, and a
//   call under a `#[cfg]` ran in every configuration.
// Handled: the visitor gives the attributes to the new expression.
#[test]
fn attributes_move_to_the_expansion_of_each_magic_method() {
    for call in [
        quote!(raise_error!("failed")),
        quote!(load().raise_error::<io::Error>()),
        quote!(load().wrap_error("loading")),
        quote!(load().raise_and_wrap_error::<io::Error>("loading")),
    ] {
        check_attributes_stay_behind("{ ", |attributes| quote!({ #attributes #call; }));
        check_attributes_stay_behind("{ ", |attributes| quote!({ #attributes #call }));
        check_attributes_stay_behind(
            "[first , ",
            |attributes| quote!({ [first, #attributes #call] }),
        );
    }
}

// Property: for all magic calls inside an expression under attributes, the attributes stay on that
//   expression alone.
// Inputs: a call around the magic call, an ordinary method after it, and a magic method after it.
#[test]
fn attributes_of_an_outer_expression_stay_on_it() {
    for outer in [
        quote!(Err(raise_error!("failed"))),
        quote!(load().raise_error::<io::Error>().ok()),
        quote!(load().raise_error::<io::Error>().wrap_error("outer")),
    ] {
        check_attributes_stay_behind("{ ", |attributes| quote!({ #attributes #outer; }));
    }
}

// Property: the attributes of a magic method inside another macro's body move to its expansion.
// Reaches: the body holds a magic name, so the visitor parses it as expressions.
#[test]
fn attributes_inside_a_macro_body_move_to_the_expansion() {
    check_attributes_stay_behind("[first , ", |attributes| {
        quote!({ vec![first, #attributes load().raise_error::<io::Error>()] })
    });
}
