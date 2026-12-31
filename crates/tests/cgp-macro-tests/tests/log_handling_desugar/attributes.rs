//! An attribute on a magic macro moves to the block that replaces it.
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

// Property: for a macro of a fixed level and `log_any_level!`, as a statement, a tail, and an
//   element, the rewrite of the call under attributes is the attributes and then the rewrite of
//   the plain call, with its bounds.
// Relies on: `expansion.rs` checks the rewrite of the plain call against the table.
// Concern: the visitor replaces the call by a new expression, so the attributes were lost, and a
//   log call under a `#[cfg]` logged in every configuration.
// Handled: the visitor gives the attributes to the block.
#[test]
fn attributes_move_to_the_block_of_each_macro() {
    for call in [
        quote!(log_info!(id = 1; "started")),
        quote!(log_any_level!(level, "started")),
    ] {
        check_attributes_stay_behind("{ ", |attributes| quote!({ #attributes #call; }));
        check_attributes_stay_behind("{ ", |attributes| quote!({ #attributes #call }));
        check_attributes_stay_behind(
            "(first , ",
            |attributes| quote!({ (first, #attributes #call) }),
        );
    }
}
