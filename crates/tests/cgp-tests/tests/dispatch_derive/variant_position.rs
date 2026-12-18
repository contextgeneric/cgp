//! Dispatch on a borrowed argument reaches the provider wired for the variant's payload, whichever
//! variant the value holds.

use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> Result<String, Error>;
}

#[derive(Debug, CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
    Triangle(Triangle),
}

#[derive(Debug, CgpData)]
pub enum Single {
    Only(Circle),
}

#[derive(Debug)]
pub struct Circle(pub u32);
#[derive(Debug)]
pub struct Square(pub u32);
#[derive(Debug)]
pub struct Triangle(pub u32);

#[cgp_impl(new EncodeCircle)]
#[use_type(HasErrorType.Error)]
impl Encoder<Circle> {
    fn encode(&self, value: &Circle) -> Result<String, Error> {
        Ok(format!("circle {}", value.0))
    }
}

#[cgp_impl(new EncodeSquare)]
#[use_type(HasErrorType.Error)]
impl Encoder<Square> {
    fn encode(&self, value: &Square) -> Result<String, Error> {
        Ok(format!("square {}", value.0))
    }
}

#[cgp_impl(new EncodeTriangle)]
#[use_type(HasErrorType.Error)]
impl Encoder<Triangle> {
    fn encode(&self, value: &Triangle) -> Result<String, Error> {
        Ok(format!("triangle {}", value.0))
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        ErrorTypeProviderComponent: UseType<String>,

        @EncoderComponent.Circle: EncodeCircle,
        @EncoderComponent.Square: EncodeSquare,
        @EncoderComponent.Triangle: EncodeTriangle,
        @EncoderComponent.{Shape, Single}: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: [Shape, Single],
    }
}

// Property: for all variants `V(p)` of `Shape`, `App.encode(&Shape::V(p))` equals
//   `App.encode(&p)`, the call that the payload's provider answers.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk matches its first, middle, and last
//   step in turn; the expected value is the payload's own call, which bypasses `UseDispatch`.
#[test]
fn dispatch_matches_each_variant_by_ref() {
    let cases = [
        (Shape::Circle(Circle(1)), App.encode(&Circle(1))),
        (Shape::Square(Square(2)), App.encode(&Square(2))),
        (Shape::Triangle(Triangle(3)), App.encode(&Triangle(3))),
    ];

    for (shape, expected) in cases {
        assert_eq!(App.encode(&shape), expected, "the encoding of {shape:?}");
    }

    assert_eq!(
        App.encode(&Shape::Square(Square(2))),
        Ok("square 2".to_owned())
    );
}

// Property: for an enum with one variant, `UseDispatch` matches that variant, whose remainder after
//   one step is empty.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Single::Only` is the only variant, so the walk's first step matches and its `Void`
//   step is never reached.
#[test]
fn dispatch_matches_the_only_variant() {
    assert_eq!(
        App.encode(&Single::Only(Circle(4))),
        Ok("circle 4".to_owned())
    );
}
