//! The block that replaces a magic macro takes its attributes.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use cgp_macro_core::visitors::QualifiedSelf;
use proc_macro2::TokenStream;
use quote::quote;

use super::desugar;

/// Checks that the rewrite keeps attributes in their place, directly after the text `before`, and
/// that they change nothing else in the body or the bounds.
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
//   element, a call under attributes becomes those attributes followed by the rewrite of the plain
//   call. Its bounds are the same.
// Relies on: `expansion.rs` checks the rewrite of the plain call against the table.
// Concern: an earlier version of the visitor lost the attributes when it replaced the call, so a
//   log call under a `#[cfg]` logged in every configuration.
// Handled: the visitor gives the block the attributes of the call.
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
