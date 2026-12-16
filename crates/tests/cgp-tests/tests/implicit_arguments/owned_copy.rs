//! Bare owned `#[implicit]` arguments read through `CopyField` and copy the
//! context's field value.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new AreaFromFields)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

delegate_and_check_components! {
    Rectangle {
        AreaCalculatorComponent: AreaFromFields,
    }
}

#[cgp_component(OriginDistanceCalculator)]
pub trait CanCalculateOriginDistance {
    fn origin_distance(&self) -> f64;
}

#[cgp_impl(new PointDistance)]
impl OriginDistanceCalculator {
    fn origin_distance(&self, #[implicit] point: (f64, f64)) -> f64 {
        (point.0 * point.0 + point.1 * point.1).sqrt()
    }
}

#[derive(HasField)]
pub struct Location {
    pub point: (f64, f64),
}

delegate_and_check_components! {
    Location {
        OriginDistanceCalculatorComponent: PointDistance,
    }
}

// Property: for all contexts with a field `x: T` where `T: Copy`, a bare owned
// `#[implicit] x: T` binds a value equal to the field, through `#[cgp_fn]` and
// `#[cgp_impl]`, for an `f64` and a tuple field.
// Relies on: `CopyField`'s `ValueGetter` impl over `UseContext`'s `FieldGetter`
// impl and `copy_value`.
// Reaches: each context holds the named field with the argument's type.
#[test]
fn bare_owned_implicits_copy_their_fields() {
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    assert_eq!(rectangle.rectangle_area(), 12.0);
    assert_eq!(rectangle.area(), 12.0);

    let location = Location { point: (3.0, 4.0) };
    assert_eq!(location.origin_distance(), 5.0);
}
