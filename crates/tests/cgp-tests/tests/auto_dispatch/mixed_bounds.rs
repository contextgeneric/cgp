//! `#[cgp_auto_dispatch]` on a trait with two bounds on one parameter, one of which names `Self`.
//!
//! The walk has no `Self`, so it states the bounds that do not name it, which its signatures need:
//! of `P: Iterator + PartialEq<Self>`, the output `Option<P::Item>` needs `Iterator`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md.

use cgp::prelude::*;

pub struct Circle;

pub struct Square;

#[derive(CgpVariant)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_auto_dispatch]
pub trait CanPick<P>
where
    P: Iterator + PartialEq<Self>,
    Self: Sized,
{
    fn pick(&self, items: P) -> Option<P::Item>;
}

impl<P: Iterator + PartialEq<Circle>> CanPick<P> for Circle {
    fn pick(&self, items: P) -> Option<P::Item> {
        if items == *self {
            items.into_iter().next()
        } else {
            None
        }
    }
}

impl<P: Iterator + PartialEq<Square>> CanPick<P> for Square {
    fn pick(&self, items: P) -> Option<P::Item> {
        if items == *self {
            items.into_iter().last()
        } else {
            None
        }
    }
}

/// Counts from its value to 9, and equals every payload but not the enum.
pub struct Digits(pub u8);

impl Iterator for Digits {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let digit = self.0;
        self.0 += 1;
        (digit < 10).then_some(digit)
    }
}

impl PartialEq<Circle> for Digits {
    fn eq(&self, _other: &Circle) -> bool {
        true
    }
}

impl PartialEq<Square> for Digits {
    fn eq(&self, _other: &Square) -> bool {
        true
    }
}

impl PartialEq<Shape> for Digits {
    fn eq(&self, _other: &Shape) -> bool {
        false
    }
}

// Concern: one predicate holds both bounds on `P`, and the one that names `Self` could take
//   `Iterator` with it, so that the walk could not name `P::Item`.
// Handled: the walk keeps each bound of a predicate that does not name `Self`.
// Property: for all variants `Shape::V(p)`, `Shape::V(p).pick(items)` returns `p.pick(items)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Inputs: the two payloads pick different digits, so a call of the wrong one would show.
#[test]
fn a_bound_that_names_self_leaves_the_other_to_the_walk() {
    assert_eq!(Shape::Circle(Circle).pick(Digits(3)), Some(3));
    assert_eq!(Shape::Square(Square).pick(Digits(3)), Some(9));
}
