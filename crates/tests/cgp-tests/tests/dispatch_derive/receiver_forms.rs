//! Dispatch on the receiver: a component whose methods mark `&self`, `&mut self`, or `self` makes
//! an enum implement its consumer trait by calling each variant's payload, whether the payload
//! implements the trait directly or through its own wiring, is a foreign type, or is `Nil`.

use core::fmt::Debug;

use cgp::core::component::UseDispatch;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait HasArea {
    fn area(#[dispatch] &self) -> u64;
}

#[cgp_component(Scaler)]
#[derive_dispatch]
pub trait CanScale {
    fn scale(#[dispatch] &mut self, factor: u64);
}

#[cgp_component(Describer)]
#[derive_dispatch]
pub trait CanDescribe {
    fn describe(#[dispatch] self) -> String;
}

#[cgp_component(Offsetter)]
#[derive_dispatch]
pub trait CanOffset {
    fn offset(#[dispatch] &self, before: u64, after: &str) -> String;
}

#[derive(Debug, PartialEq)]
pub struct Circle {
    pub radius: u64,
}

#[derive(Debug, PartialEq, HasField)]
pub struct Rectangle {
    pub width: u64,
    pub height: u64,
}

// `Circle` implements every consumer trait directly.
impl HasArea for Circle {
    fn area(&self) -> u64 {
        3 * self.radius * self.radius
    }
}

impl CanScale for Circle {
    fn scale(&mut self, factor: u64) {
        self.radius *= factor;
    }
}

impl CanDescribe for Circle {
    fn describe(self) -> String {
        format!("circle {}", self.radius)
    }
}

impl CanOffset for Circle {
    fn offset(&self, before: u64, after: &str) -> String {
        format!("circle {before} {after}")
    }
}

// `Rectangle` implements them through its own wiring.
#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: u64, #[implicit] height: u64) -> u64 {
        width * height
    }
}

#[cgp_impl(new ScaleRectangle)]
impl Scaler for Rectangle {
    fn scale(&mut self, factor: u64) {
        self.width *= factor;
        self.height *= factor;
    }
}

#[cgp_new_provider]
impl<Context: Debug> Describer<Context> for DescribeDebug {
    fn describe(context: Context) -> String {
        format!("{context:?}")
    }
}

#[cgp_impl(new OffsetRectangle)]
impl Offsetter for Rectangle {
    fn offset(&self, before: u64, after: &str) -> String {
        format!("rectangle {before} {after}")
    }
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
        ScalerComponent: ScaleRectangle,
        DescriberComponent: DescribeDebug,
        OffsetterComponent: OffsetRectangle,
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

delegate_components! {
    Shape {
        [
            AreaCalculatorComponent,
            ScalerComponent,
            DescriberComponent,
            OffsetterComponent,
        ]: UseDispatch,
    }
}

check_components! {
    Shape {
        AreaCalculatorComponent,
        ScalerComponent,
        DescriberComponent,
        OffsetterComponent,
    }
}

// A foreign payload, a fieldless variant, and a nested enum that dispatches again.
impl HasArea for u64 {
    fn area(&self) -> u64 {
        *self
    }
}

impl HasArea for Nil {
    fn area(&self) -> u64 {
        0
    }
}

#[derive(Debug, CgpData)]
pub enum Measure {
    Shape(Shape),
    Raw(u64),
    Empty,
}

delegate_components! {
    Measure {
        AreaCalculatorComponent: UseDispatch,
    }
}

check_components! {
    Measure {
        AreaCalculatorComponent,
    }
}

fn circle() -> Circle {
    Circle { radius: 2 }
}

fn rectangle() -> Rectangle {
    Rectangle {
        width: 2,
        height: 3,
    }
}

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).area()` equals `p.area()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk takes its first and its last step;
//   the expected value is the payload's own call, which bypasses `UseDispatch`.
#[test]
fn dispatch_on_a_ref_receiver_matches_each_variant() {
    assert_eq!(Shape::Circle(circle()).area(), circle().area());
    assert_eq!(Shape::Rectangle(rectangle()).area(), rectangle().area());
    assert_eq!(Shape::Rectangle(rectangle()).area(), 6);
}

// Property: for all variants `V(p)` of `Shape` and all `k`, `Shape::V(p).scale(k)` leaves
//   `Shape::V(q)`, where `q` is `p` after `p.scale(k)`.
// Relies on: `#[derive(CgpData)]`'s mutable extractor, which yields a mutable borrow of the
//   variant's payload.
// Reaches: each value holds a different variant, and the payload's own call scales a copy that
//   the expected value wraps in the same variant.
#[test]
fn dispatch_on_a_mut_receiver_changes_the_payload_in_place() {
    let mut shape = Shape::Rectangle(rectangle());
    let mut expected = rectangle();

    shape.scale(2);
    expected.scale(2);
    assert_eq!(shape, Shape::Rectangle(expected));

    let mut shape = Shape::Circle(circle());
    shape.scale(3);
    assert_eq!(shape, Shape::Circle(Circle { radius: 6 }));
}

// Property: for all variants `V(p)` of `Shape`, `Shape::V(p).describe()` equals `p.describe()`.
// Relies on: `#[derive(CgpData)]`'s owned extractor, which moves the variant's payload out.
// Reaches: each value holds a different variant, and each payload reaches a different
//   implementation: `Circle`'s own impl and `Rectangle`'s wired `DescribeDebug`.
#[test]
fn dispatch_on_an_owned_receiver_moves_the_payload() {
    assert_eq!(Shape::Circle(circle()).describe(), circle().describe());
    assert_eq!(
        Shape::Rectangle(rectangle()).describe(),
        "Rectangle { width: 2, height: 3 }"
    );
}

// Property: for all variants `V(p)` and all `b`, `a`, `Shape::V(p).offset(b, a)` equals
//   `p.offset(b, a)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the two extra arguments take distinct values that each payload's call returns in
//   order, so a swapped or dropped argument changes the result.
#[test]
fn dispatch_on_the_receiver_forwards_the_other_arguments() {
    assert_eq!(
        Shape::Circle(circle()).offset(7, "end"),
        circle().offset(7, "end")
    );
    assert_eq!(
        Shape::Rectangle(rectangle()).offset(7, "end"),
        "rectangle 7 end"
    );
}

// Property: for each variant `V(p)` of `Measure`, `Measure::V(p).area()` equals `p.area()`, for
//   a payload that is itself a dispatching enum, a foreign type, and the `Nil` of a fieldless
//   variant.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Measure::Shape` takes the walk twice, once in `Measure` and once in `Shape`; `Raw`
//   reaches `u64`'s impl, which would conflict with `#[cgp_auto_dispatch]`'s blanket impl, and
//   `Empty` reaches `Nil`'s.
#[test]
fn dispatch_on_the_receiver_reaches_nested_foreign_and_nil_payloads() {
    assert_eq!(
        Measure::Shape(Shape::Circle(circle())).area(),
        circle().area()
    );
    assert_eq!(Measure::Raw(5).area(), 5);
    assert_eq!(Measure::Empty.area(), Nil.area());
}
