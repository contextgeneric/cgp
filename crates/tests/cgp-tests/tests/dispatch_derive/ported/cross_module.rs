//! A dispatching component declared in one module, its payloads, enum, and wiring in another, and
//! the method called from a third.
//!
//! Ported from `auto_dispatch/cross_module.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

mod traits {
    use cgp::prelude::*;

    #[cgp_component(NameGetter)]
    #[derive_dispatch]
    pub trait HasName {
        fn name(#[dispatch] &self) -> &'static str;
    }
}

mod shapes {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    use super::traits::{HasName, NameGetterComponent};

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

    delegate_components! {
        Shape {
            NameGetterComponent: UseDispatch,
        }
    }
}

use shapes::{Circle, Shape, Square};
use traits::HasName;

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).name()` equals `p.name()`, called
//   from a module that sees only the consumer trait and the enum.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the walk traits are emitted beside the component in `traits`, with the provider
//   trait's visibility, so `UseDispatch`'s impl resolves in `shapes`; each value holds a
//   different variant.
#[test]
fn dispatch_across_modules() {
    assert_eq!(Shape::Circle(Circle).name(), Circle.name());
    assert_eq!(Shape::Square(Square).name(), "square");
}
