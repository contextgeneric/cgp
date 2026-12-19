//! `#[cgp_auto_dispatch]` on a trait whose `where` clause bounds `Self`, and on a method with
//! `where Self: Sized`.
//!
//! A trait-level `where Self: Clone` bounds every implementer, as a supertrait does, so it
//! bounds the enum and each payload, and so does a bound on a supertrait's type, as
//! `where Self::Error: Debug`. A method's `where Self: Sized` holds for the enum and for
//! each sized payload, and the walk keeps it.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use core::fmt::Debug;

use cgp::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Circle;

#[derive(Clone, Debug, PartialEq)]
pub struct Square;

#[derive(Clone, Debug, PartialEq, CgpVariant)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_auto_dispatch]
pub trait HasName<T>
where
    Self: Clone,
    T: From<&'static str>,
{
    fn name(&self) -> T;
}

impl<T: From<&'static str>> HasName<T> for Circle {
    fn name(&self) -> T {
        T::from("circle")
    }
}

impl<T: From<&'static str>> HasName<T> for Square {
    fn name(&self) -> T {
        T::from("square")
    }
}

/// Uses the `Clone` that the trait's `where` clause gives every implementer.
fn name_twice<S: HasName<String>>(shape: &S) -> (String, String) {
    (shape.name(), shape.clone().name())
}

#[cgp_auto_dispatch]
pub trait HasSides {
    fn sides(&self) -> u8
    where
        Self: Sized;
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

// Property: for all variants `Shape::V(p)`, `Shape::V(p).name()` returns `p.name()`, and the
//   enum meets the trait's `where Self: Clone`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder; the derived `Clone` of `Shape`.
// Reaches: `Square` is `Shape`'s second variant, so its call misses the walk's first step.
#[test]
fn where_self_bounds_the_enum_and_its_payloads() {
    assert_eq!(
        name_twice(&Shape::Circle(Circle)),
        ("circle".to_owned(), "circle".to_owned()),
        "the first variant"
    );
    assert_eq!(
        name_twice(&Shape::Square(Square)),
        ("square".to_owned(), "square".to_owned()),
        "the last variant"
    );
}

// Property: for all variants `Shape::V(p)`, `Shape::V(p).sides()` returns `p.sides()` for a
//   method with `where Self: Sized`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its call misses the walk's first step.
#[test]
fn self_sized_method_dispatches_to_the_held_variant() {
    assert_eq!(Shape::Circle(Circle).sides(), 0, "the first variant");
    assert_eq!(Shape::Square(Square).sides(), 4, "the last variant");
}

pub trait HasErrorKind {
    type Error;
}

impl HasErrorKind for Shape {
    type Error = String;
}

impl HasErrorKind for Circle {
    type Error = String;
}

impl HasErrorKind for Square {
    type Error = String;
}

#[cgp_auto_dispatch]
pub trait HasCorners: HasErrorKind
where
    Self::Error: Debug,
{
    fn corners(&self) -> u8;
}

impl HasCorners for Circle {
    fn corners(&self) -> u8 {
        0
    }
}

impl HasCorners for Square {
    fn corners(&self) -> u8 {
        4
    }
}

// Property: for all variants `Shape::V(p)`, `Shape::V(p).corners()` returns `p.corners()` for a
//   trait whose `where` clause bounds a supertrait's type on `Self`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its call misses the walk's first step.
#[test]
fn where_on_a_supertrait_type_bounds_the_enum_and_its_payloads() {
    assert_eq!(Shape::Circle(Circle).corners(), 0, "the first variant");
    assert_eq!(Shape::Square(Square).corners(), 4, "the last variant");
}
