//! A payload that is itself an extensible enum, which implements the trait through the
//! same blanket impl.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Outer {
    Inner(Inner),
    Leaf(Leaf),
}

#[derive(CgpData)]
pub enum Inner {
    Circle(Circle),
    Square(Square),
}

pub struct Leaf;
pub struct Circle;
pub struct Square;

#[cgp_auto_dispatch]
pub trait HasName {
    fn name(&self) -> &'static str;
}

impl HasName for Leaf {
    fn name(&self) -> &'static str {
        "leaf"
    }
}

impl HasName for Circle {
    fn name(&self) -> &'static str {
        "circle"
    }
}

impl HasName for Square {
    fn name(&self) -> &'static str {
        "square"
    }
}

// Concern: the walk step for `Outer::Inner` requires `Inner: HasName`, which only the
//   blanket impl gives, so the bound could overlap with itself or fail to resolve.
// Handled: `Inner`'s impl is the blanket impl for `Inner`, whose own walk ends at its
//   payloads' impls, so the two walks nest without a cycle.
// Property: for all `i: Inner`, `Outer::Inner(i).name() == i.name()`, and
//   `Outer::Leaf(l).name() == l.name()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the values reach both steps of the outer walk and both of the inner one.
#[test]
fn a_nested_enum_payload_dispatches_through_its_own_walk() {
    assert_eq!(
        Outer::Inner(Inner::Circle(Circle)).name(),
        "circle",
        "first, then first"
    );
    assert_eq!(
        Outer::Inner(Inner::Square(Square)).name(),
        "square",
        "first, then last"
    );
    assert_eq!(Outer::Leaf(Leaf).name(), "leaf", "the outer last");
}
