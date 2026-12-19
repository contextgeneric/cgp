//! A dispatch trait whose method has a raw identifier as its name, `r#type`. The
//! hidden walk trait is named from the unrawed name, `__CgpDispatchWalk__HasKind__type`,
//! since `r#` cannot appear inside a longer identifier, while the trait and the blanket
//! impl keep `r#type`. The expansion compiles only when the walk's name is valid, so the
//! runtime test below is the check, without a snapshot.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

pub struct Circle;

pub struct Square;

#[cgp_auto_dispatch]
pub trait HasKind {
    fn r#type(&self) -> &'static str;
}

impl HasKind for Circle {
    fn r#type(&self) -> &'static str {
        "circle"
    }
}

impl HasKind for Square {
    fn r#type(&self) -> &'static str {
        "square"
    }
}

// Property: for all variants `Shape::V(p)`, `Shape::V(p).r#type() == p.r#type()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
#[test]
fn raw_method_name_dispatches_to_each_variant() {
    assert_eq!(Shape::Circle(Circle).r#type(), "circle");
    assert_eq!(Shape::Square(Square).r#type(), "square");
}
