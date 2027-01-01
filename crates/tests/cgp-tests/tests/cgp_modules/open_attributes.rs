//! A `#[cfg]` also removes an expression that `#[use_type]` rewrites: a call of an opened tuple
//! struct, or a constant of an abstract type.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use cgp::prelude::*;

pub trait HasZero {
    const ZERO: Self;
}

impl HasZero for u32 {
    const ZERO: u32 = 0;
}

#[cgp_type]
pub trait HasQuantityType {
    type Quantity: HasZero + Copy;
}

#[cgp_module]
#[use_type(HasQuantityType.Quantity)]
pub mod pairs {
    use super::HasQuantityType;

    /// Two quantities.
    pub struct Pair(pub Quantity, pub Quantity);
}

pub struct App;

delegate_components! {
    App {
        QuantityTypeProviderComponent: UseType<u32>,
    }
}

/// The lengths of two arrays, one of tuple structs and one of constants. Each has an element that
/// the `#[cfg]` removes.
#[cgp_fn]
#[use_type(HasQuantityType.Quantity, Pairs.{open Pair})]
pub fn lengths(&self, quantity: Quantity) -> (usize, usize) {
    let opened = [
        Pair(quantity, quantity),
        #[cfg(false)]
        Pair(quantity, quantity),
    ];
    let constants = [
        Quantity::ZERO,
        #[cfg(false)]
        Quantity::ZERO,
    ];
    (opened.len(), constants.len())
}

// Property: for both rewrites, an element under a `#[cfg]` that is off is not in the array.
// Relies on: `use_type_desugar/attributes.rs` in `cgp-macro-tests` checks that the new expression
//   has the attribute.
#[test]
fn element_that_is_configured_out_is_gone() {
    assert_eq!(App.lengths(1), (1, 1));
}
