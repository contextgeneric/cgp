//! An attribute on an expression that `#[use_type]` replaces moves to the new expression.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use quote::quote;

use super::{block_text, body_text, transform};

// Property: for a path of an abstract type and a call of an opened tuple struct, the rewrite keeps
//   the attributes in their order, in front of the new expression.
// Concern: each is replaced by a new expression, so the attributes were lost, and an element under
//   a `#[cfg]` stayed in every configuration.
// Handled: both replacements take the attributes of the old expression.
#[test]
fn attributes_move_to_the_new_expression() {
    let path = transform(
        quote!(HasQuantity.Quantity),
        quote!({
            [
                first,
                #[allow(unused)]
                #[cfg(feature = "strict")]
                Quantity::ZERO,
            ]
        }),
    );
    assert_eq!(
        body_text(&path),
        block_text(quote!({
            [
                first,
                #[allow(unused)]
                #[cfg(feature = "strict")]
                <<Self as HasQuantity>::Quantity>::ZERO,
            ]
        })),
        "a path of an abstract type"
    );

    let tuple_struct = transform(
        quote!(Transfers.{open Pair}),
        quote!({
            [
                first,
                #[allow(unused)]
                #[cfg(feature = "strict")]
                Pair(a, b),
            ]
        }),
    );
    assert_eq!(
        body_text(&tuple_struct),
        block_text(quote!({
            [
                first,
                #[allow(unused)]
                #[cfg(feature = "strict")]
                Pair::<Self> { 0: a, 1: b },
            ]
        })),
        "a call of an opened tuple struct"
    );
}
