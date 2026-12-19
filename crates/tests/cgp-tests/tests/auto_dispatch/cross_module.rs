//! A dispatch trait declared in one module, its payloads and enum in another,
//! and the dispatched method called from a third.
//!
//! The walk and helper traits and the blanket impl are emitted beside the trait, and
//! the walk traits take the trait's visibility, so they stay reachable wherever the trait
//! is: here a `pub` trait and a `pub(crate)` one.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

mod traits {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasName {
        fn name(&self) -> &'static str;
    }

    #[cgp_auto_dispatch]
    pub(crate) trait HasSides {
        fn sides(&self) -> u8;
    }
}

mod shapes {
    use cgp::prelude::*;

    use super::traits::{HasName, HasSides};

    pub struct Circle;
    pub struct Square;

    #[derive(CgpData)]
    pub enum Shape {
        Circle(Circle),
        Square(Square),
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

    impl HasSides for Circle {
        fn sides(&self) -> u8 {
            0
        }
    }

    impl HasSides for Square {
        fn sides(&self) -> u8 {
            4
        }
    }
}

use shapes::{Circle, Shape, Square};
use traits::{HasName, HasSides};

// Concern: a walk trait less visible than the trait would leave the blanket impl
//   unusable, or private, outside the trait's module.
// Handled: each walk trait takes the trait's own visibility.
// Property: for all variants `Shape::V(p)`, each method on `Shape::V(p)` returns what it
//   returns on `p`, called from outside the trait's and the enum's modules.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
#[test]
fn dispatch_works_across_modules() {
    assert_eq!(Shape::Circle(Circle).name(), "circle", "a pub trait");
    assert_eq!(Shape::Square(Square).name(), "square", "a pub trait");
    assert_eq!(Shape::Circle(Circle).sides(), 0, "a pub(crate) trait");
    assert_eq!(Shape::Square(Square).sides(), 4, "a pub(crate) trait");
}
