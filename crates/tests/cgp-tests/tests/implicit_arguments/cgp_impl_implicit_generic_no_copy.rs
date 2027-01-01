//! A generic `#[cgp_impl]` provider whose owned `#[implicit]` argument is a type
//! parameter `Scalar` needs no `Copy` bound of its own.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_impl.md and
//! cgp-knowledge-base/cgp/reference/macros/delegate_and_check_components.md.

use core::ops::Mul;

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Scalar> {
    fn area(&self) -> Scalar;
}

#[cgp_impl(new RectangleArea)]
impl<Scalar> AreaCalculator<Scalar>
where
    Scalar: Mul<Output = Scalar>,
{
    fn area(&self, #[implicit] width: Scalar, #[implicit] height: Scalar) -> Scalar {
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
        #[check_params(f64)]
        AreaCalculatorComponent:
            RectangleArea,
    }
}

// Property: for all generic providers whose owned implicit argument is a type
// parameter `Scalar`, the provider applies to every context whose field type is
// `Copy`, without `Scalar: Copy` among the provider's own bounds.
// Relies on: `CopyField` checks `Copy` on the concrete field type at the use.
// Reaches: Rectangle holds `f64` fields, which are `Copy`.
#[test]
fn generic_provider_needs_no_copy_bound() {
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    assert_eq!(rectangle.area(), 12.0);
}
