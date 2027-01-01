//! A realistic case: a `Shape` enum with an immutable `area` method and a mutating `scale` method,
//! two components on one enum.
//!
//! Ported from `auto_dispatch/shape.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait HasArea {
    fn area(#[dispatch] &self) -> f64;
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[cgp_component(Scaler)]
#[derive_dispatch]
pub trait CanScale {
    fn scale(#[dispatch] &mut self, factor: f64);
}

impl CanScale for Circle {
    fn scale(&mut self, factor: f64) {
        self.radius *= factor;
    }
}

impl CanScale for Rectangle {
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}

delegate_components! {
    Shape {
        [AreaCalculatorComponent, ScalerComponent]: UseDispatch,
    }
}

check_components! {
    Shape {
        AreaCalculatorComponent,
        ScalerComponent,
    }
}

// Property: for all shapes `s` and factors `k`, after `s.scale(k)`, `s.area()` equals the area of
//   the payload scaled by `k`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the area is read before and after the mutable dispatch, so the scale must change the
//   payload in place for the second read to grow.
#[test]
fn dispatch_reads_and_mutates_one_enum() {
    let mut shape = Shape::Rectangle(Rectangle {
        width: 2.0,
        height: 2.0,
    });

    assert_eq!(shape.area(), 4.0);

    shape.scale(2.0);
    assert_eq!(shape.area(), 16.0);

    assert_eq!(Shape::Circle(Circle { radius: 1.0 }).area(), 3.0);
}
