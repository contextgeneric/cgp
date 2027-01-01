//! A dispatching component in a module that does not import `cgp::prelude::*`, beside local items
//! named like the traits and types the expansion uses, `HasExtractorRef`, `HasExtractorMut`,
//! `ExtractField`, `Either`, and `UseDispatch`.
//!
//! Ported from `auto_dispatch/without_prelude.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

/// Local items named like the traits and types the expansion refers to.
pub struct HasExtractorRef;
pub struct HasExtractorMut;
pub struct ExtractField;
pub struct Either;
pub struct UseDispatch;

pub struct Circle;

pub struct Square;

#[derive(cgp::prelude::CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp::prelude::cgp_component(SideCounter)]
#[derive_dispatch]
pub trait HasSides {
    fn sides(#[dispatch] &self) -> u8;

    fn scale(#[dispatch] &mut self, factor: u8) -> u8;
}

impl HasSides for Circle {
    fn sides(&self) -> u8 {
        0
    }

    fn scale(&mut self, factor: u8) -> u8 {
        factor
    }
}

impl HasSides for Square {
    fn sides(&self) -> u8 {
        4
    }

    fn scale(&mut self, factor: u8) -> u8 {
        4 * factor
    }
}

cgp::prelude::delegate_components! {
    Shape {
        SideCounterComponent: cgp::core::component::UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).sides()` equals `p.sides()` and
//   `scale` returns what `p.scale` returns.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: both walks run on the second variant, beside the local items named like the
//   expansion's traits, to which an unqualified path in the expansion would resolve.
#[test]
fn dispatch_without_the_prelude() {
    let mut shape = Shape::Square(Square);

    assert_eq!(shape.sides(), 4);
    assert_eq!(shape.scale(2), 8);
    assert_eq!(Shape::Circle(Circle).sides(), 0);
}
