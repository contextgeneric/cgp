//! An attribute on a magic macro moves to the block that replaces it.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use cgp_macro_core::visitors::QualifiedSelf;
use quote::quote;

use super::{block_text, desugar};

// Property: for a macro of a fixed level and `log_any_level!`, as a statement and as an element,
//   the rewrite of the call under attributes is the attributes in their order and then the rewrite
//   of the call without them, with the same bounds.
// Relies on: `expansion.rs` checks the rewrite of the call without attributes against the table.
// Concern: the visitor replaces the call by a new expression, so the attributes were lost, and a
//   log call under a `#[cfg]` logged in every configuration.
// Handled: `replace_expr` moves the attributes to the new expression.
#[test]
fn attributes_move_to_the_block_of_each_macro() {
    let attributes = quote!(#[allow(unused)] #[cfg(feature = "strict")]);

    for call in [
        quote!(log_info!(id = 1; "started")),
        quote!(log_any_level!(level, "started")),
    ] {
        let (plain, plain_bounds) = desugar(&QualifiedSelf::SelfType, "&self", quote!({ #call; }));
        let block = plain
            .strip_prefix("{ ")
            .and_then(|text| text.strip_suffix(" ; }"))
            .unwrap_or_else(|| panic!("one statement: {plain}"));
        let block: proc_macro2::TokenStream = block.parse().unwrap();

        for (body, expected) in [
            (
                quote!({ #attributes #call; }),
                quote!({ #attributes #block; }),
            ),
            (
                quote!({ (first, #attributes #call) }),
                quote!({ (first, #attributes #block) }),
            ),
        ] {
            let (actual, bounds) = desugar(&QualifiedSelf::SelfType, "&self", body.clone());

            assert_eq!(actual, block_text(expected), "expansion of `{body}`");
            assert_eq!(bounds, plain_bounds, "bounds of `{body}`");
        }
    }
}
