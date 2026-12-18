//! A dispatching component with a supertrait that dispatches too, whose payload impls call the
//! supertrait's method.
//!
//! `UseDispatch`'s impl requires the enum to implement the supertrait, as the provider trait's
//! bound does, and the walk requires each payload to implement it; the enum gets it by its own
//! `UseDispatch` wiring.
//!
//! Ported from `auto_dispatch/supertrait.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

pub struct Circle;

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_component(NameGetter)]
#[derive_dispatch]
pub trait HasName {
    fn name(#[dispatch] &self) -> &'static str;
}

#[cgp_component(Greeter)]
#[derive_dispatch]
pub trait CanGreet: HasName {
    fn greet(#[dispatch] &self) -> String;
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

impl CanGreet for Circle {
    fn greet(&self) -> String {
        format!("hello, {}", self.name())
    }
}

impl CanGreet for Square {
    fn greet(&self) -> String {
        format!("hi, {}", self.name())
    }
}

delegate_components! {
    Shape {
        [NameGetterComponent, GreeterComponent]: UseDispatch,
    }
}

check_components! {
    Shape {
        NameGetterComponent,
        GreeterComponent,
    }
}

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).greet()` equals `p.greet()`, and the
//   enum's own `name()` dispatches too.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, and each payload's `greet` calls its own `name`.
#[test]
fn dispatch_a_component_with_a_supertrait() {
    assert_eq!(Shape::Square(Square).greet(), Square.greet());
    assert_eq!(Shape::Circle(Circle).greet(), "hello, circle");
    assert_eq!(Shape::Circle(Circle).name(), "circle");
}
