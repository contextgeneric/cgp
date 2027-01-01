//! A dispatching component in a module that already holds free functions named like the trait's
//! method and like the walk's method, `area` and `dispatch`; the generated items call both methods
//! through their traits, so neither function is called in their place.
//!
//! Ported from `auto_dispatch/method_name_in_scope.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Shape {
    Square(Square),
}

pub struct Square {
    pub side: f64,
}

// Free functions named like the trait's method and like the walk's method, in the same module.
pub fn area(side: f64) -> f64 {
    side * side
}

pub fn dispatch() -> f64 {
    -1.0
}

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait HasArea {
    fn area(#[dispatch] &self) -> f64;
}

impl HasArea for Square {
    fn area(&self) -> f64 {
        area(self.side)
    }
}

delegate_components! {
    Shape {
        AreaCalculatorComponent: UseDispatch,
    }
}

// Property: for all `s`, `Shape::Square(s).area()` equals `s.area()`, beside free functions named
//   `area` and `dispatch`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the only variant's step matches.
#[test]
fn dispatch_beside_free_functions_with_the_same_names() {
    assert_eq!(Shape::Square(Square { side: 3.0 }).area(), 9.0);
    assert_eq!(dispatch(), -1.0);
}
