//! Dispatch through each form of the marked argument, owned, borrowed, and mutably borrowed, with
//! the marker first or after other arguments, in methods with and without a receiver.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[derive(Debug, PartialEq, CgpData)]
pub enum Number {
    Small(Small),
    Large(Large),
}

#[derive(Debug, PartialEq)]
pub struct Small(pub u8);
#[derive(Debug, PartialEq)]
pub struct Large(pub u64);

#[cgp_component(Describer)]
#[derive_dispatch]
pub trait CanDescribe<T> {
    // The marker comes after two arguments, which the payload's provider returns in order.
    fn describe(&self, prefix: &str, count: u32, #[dispatch] value: T, suffix: char) -> String;
}

#[cgp_component(Bumper)]
#[derive_dispatch]
pub trait CanBump<T> {
    // A mutable borrow, marked first.
    fn bump(&self, #[dispatch] value: &mut T, by: u8);
}

#[cgp_component(Parser)]
#[derive_dispatch]
pub trait CanParseFrom<T> {
    // A method without a receiver.
    fn kind(#[dispatch] value: &T, label: &str) -> String;
}

#[cgp_impl(new DescribeSmall)]
impl Describer<Small> {
    fn describe(&self, prefix: &str, count: u32, value: Small, suffix: char) -> String {
        format!("{prefix}/{count}/small {}/{suffix}", value.0)
    }
}

#[cgp_impl(new DescribeLarge)]
impl Describer<Large> {
    fn describe(&self, prefix: &str, count: u32, value: Large, suffix: char) -> String {
        format!("{prefix}/{count}/large {}/{suffix}", value.0)
    }
}

#[cgp_impl(new BumpSmall)]
impl Bumper<Small> {
    fn bump(&self, value: &mut Small, by: u8) {
        value.0 += by;
    }
}

#[cgp_impl(new BumpLarge)]
impl Bumper<Large> {
    fn bump(&self, value: &mut Large, by: u8) {
        value.0 += u64::from(by) * 1000;
    }
}

#[cgp_impl(new ParseSmall)]
impl Parser<Small> {
    fn kind(value: &Small, label: &str) -> String {
        format!("{label}: small {}", value.0)
    }
}

#[cgp_impl(new ParseLarge)]
impl Parser<Large> {
    fn kind(value: &Large, label: &str) -> String {
        format!("{label}: large {}", value.0)
    }
}

pub struct App;

delegate_components! {
    App {
        open { DescriberComponent, BumperComponent, ParserComponent };

        @DescriberComponent.Small: DescribeSmall,
        @DescriberComponent.Large: DescribeLarge,
        @DescriberComponent.Number: UseDispatch,
        @BumperComponent.Small: BumpSmall,
        @BumperComponent.Large: BumpLarge,
        @BumperComponent.Number: UseDispatch,
        @ParserComponent.Small: ParseSmall,
        @ParserComponent.Large: ParseLarge,
        @ParserComponent.Number: UseDispatch,
    }
}

check_components! {
    App {
        DescriberComponent: Number,
        BumperComponent: Number,
        ParserComponent: Number,
    }
}

// Property: for all variants `V(p)` and other arguments `a, b, c`,
//   `App.describe(a, b, Number::V(p), c)` equals `App.describe(a, b, p, c)`: the owned payload
//   takes the marker's place, and the arguments before and after it keep their order.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the marker is third, so a walk that swapped or dropped an argument would change the
//   provider's output, which echoes every argument in order.
#[test]
fn dispatch_forwards_arguments_around_an_owned_marker() {
    assert_eq!(
        App.describe("p", 7, Number::Small(Small(1)), '!'),
        App.describe("p", 7, Small(1), '!'),
    );
    assert_eq!(
        App.describe("q", 8, Number::Large(Large(2)), '?'),
        "q/8/large 2/?",
    );
}

// Property: for all variants `V(p)` and `by`, `App.bump(&mut Number::V(p), by)` changes the
//   payload as `App.bump(&mut p, by)` does.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the marker is first, before `by`, and each variant's provider changes it differently.
#[test]
fn dispatch_mutates_the_payload_through_a_mutable_marker() {
    let mut small = Number::Small(Small(1));
    App.bump(&mut small, 2);
    assert_eq!(small, Number::Small(Small(3)));

    let mut large = Number::Large(Large(1));
    App.bump(&mut large, 2);
    assert_eq!(large, Number::Large(Large(2001)));
}

// Property: for a method without a receiver and all variants `V(p)`,
//   `App::kind(&Number::V(p), label)` equals `App::kind(&p, label)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method has no context argument, so the marked argument is the first input of the
//   provider method, at the position `extract_dispatch` recorded.
#[test]
fn dispatch_without_a_receiver() {
    assert_eq!(
        <App as CanParseFrom<Number>>::kind(&Number::Small(Small(5)), "n"),
        <App as CanParseFrom<Small>>::kind(&Small(5), "n"),
    );
    assert_eq!(
        <App as CanParseFrom<Number>>::kind(&Number::Large(Large(6)), "m"),
        "m: large 6",
    );
}
