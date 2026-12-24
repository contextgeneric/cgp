//! A dispatching component whose method has a raw identifier as its name, `r#type`; its walk is
//! named from the unrawed name, `__CgpDispatchWalk__KindGetter__type`.
//!
//! Ported from `auto_dispatch/raw_method_name.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

pub struct Circle;

pub struct Square;

#[cgp_component(KindGetter)]
#[derive_dispatch]
pub trait HasKind {
    fn r#type(#[dispatch] &self) -> &'static str;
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

delegate_components! {
    Shape {
        KindGetterComponent: UseDispatch,
    }
}

check_components! {
    Shape {
        KindGetterComponent,
    }
}

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).r#type()` equals `p.r#type()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant.
#[test]
fn dispatch_a_method_with_a_raw_name() {
    assert_eq!(Shape::Circle(Circle).r#type(), Circle.r#type());
    assert_eq!(Shape::Square(Square).r#type(), "square");
}
