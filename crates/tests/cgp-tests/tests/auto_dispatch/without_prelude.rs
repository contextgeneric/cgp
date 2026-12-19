//! `#[cgp_auto_dispatch]` in a module that does not import `cgp::prelude::*`.
//!
//! The expansion names the extractor traits, the variant list's types, and `HasFields`
//! through their fully qualified `::cgp::macro_prelude` paths, so the macro works when
//! invoked by path alone, and items in the caller's module named like those, here local
//! `HasFields`, `ExtractField`, `FinalizeExtract`, `Either`, `Field`, `Void`,
//! `HasExtractorRef`, and `HasExtractorMut`, do not capture them.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

/// Local items named like the traits and types the expansion refers to.
pub struct HasFields;
pub struct ExtractField;
pub struct FinalizeExtract;
pub struct Either;
pub struct Field;
pub struct Void;
pub struct HasExtractorRef;
pub struct HasExtractorMut;

pub struct Circle;

pub struct Square;

#[derive(cgp::prelude::CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp::prelude::cgp_auto_dispatch]
pub trait HasSides {
    fn sides(&self) -> u8;

    fn scale(&mut self, factor: u8) -> u8;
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

// Concern: a local item named like a trait or type the walk names could capture that name.
// Handled: the expansion names each through `::cgp::macro_prelude`.
// Property: for all variants `Shape::V(p)`, each method on `Shape::V(p)` returns what it
//   returns on `p`.
// Relies on: `#[derive(cgp::prelude::CgpData)]`'s extractors, which yield each variant's
//   payload and rule it out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
#[test]
fn dispatch_works_beside_local_items_named_like_the_walks_names() {
    let mut circle = Shape::Circle(Circle);
    let mut square = Shape::Square(Square);

    assert_eq!(circle.sides(), 0, "sides on Circle");
    assert_eq!(square.sides(), 4, "sides on Square");
    assert_eq!(circle.scale(2), 2, "scale on Circle");
    assert_eq!(square.scale(2), 8, "scale on Square");
}
