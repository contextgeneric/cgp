//! A `#[cfg]` on an expression that `#[use_type]` replaces removes it: a call of an opened tuple
//! struct, and a constant of an abstract type.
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

/// The lengths of an array of tuple structs and of one of constants, each with a removed element.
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

// Property: for both expressions, one under a `#[cfg]` that is off is gone.
// Relies on: `cgp-macro-tests`' `use_type_desugar/attributes.rs`, by which the attribute stands on
//   the new expression.
#[test]
fn element_that_is_configured_out_is_gone() {
    assert_eq!(App.lengths(1), (1, 1));
}
