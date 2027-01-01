//! `#[cgp_auto_dispatch]` in a module that already holds a free function with the
//! same name as a trait's method, and two dispatch traits that share a method name.
//! The macro emits no item named after a method alone: each method's walk is a hidden
//! trait named after its trait and method, `__CgpDispatchWalk__HasArea__area`, whose
//! method is `dispatch`. So neither the module's `area` nor a second trait's `area`
//! collides with the expansion (`E0428`).
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Shape {
    Square(Square),
}

pub struct Square {
    pub side: f64,
}

// A free function named like the trait's method, in the same module.
pub fn area(side: f64) -> f64 {
    side * side
}

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

// A second dispatch trait with a method of the same name, in the same module.
#[cgp_auto_dispatch]
pub trait CanScaleArea {
    fn area(&self, factor: f64) -> f64;
}

impl HasArea for Square {
    fn area(&self) -> f64 {
        area(self.side)
    }
}

impl CanScaleArea for Square {
    fn area(&self, factor: f64) -> f64 {
        area(self.side) * factor
    }
}

// Concern: a free function or a second trait's method named like a dispatch method
//   could clash with an item that the expansion names after the method.
// Handled: the walk traits are named after the trait as well as the method, and the
//   expansion declares no item named after the method alone.
// Property: for all variants `Shape::V(p)`, each trait's `area` on `Shape::V(p)` returns
//   what it returns on `p`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn method_names_beside_a_free_function_and_another_trait_dispatch() {
    let shape = Shape::Square(Square { side: 3.0 });
    assert_eq!(HasArea::area(&shape), 9.0, "HasArea::area");
    assert_eq!(CanScaleArea::area(&shape, 2.0), 18.0, "CanScaleArea::area");
}
