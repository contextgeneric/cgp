//! A `#[track_caller]` method of a dispatch trait, whose payload's impl reads
//! `Location::caller()` through the blanket impl and the walk.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use core::panic::Location;

use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_auto_dispatch]
pub trait CanLocate {
    #[track_caller]
    fn locate(&self) -> &'static Location<'static>;
}

impl CanLocate for Foo {
    fn locate(&self) -> &'static Location<'static> {
        Location::caller()
    }
}

impl CanLocate for Bar {
    fn locate(&self) -> &'static Location<'static> {
        Location::caller()
    }
}

// Concern: the blanket impl and the walk stand between the call and the payload's impl, so
//   either one without `#[track_caller]` would stop the caller's location in generated code.
// Handled: the trait's `#[track_caller]` applies to every impl of it, the blanket impl
//   included, and each walk method takes the trait method's `#[track_caller]`.
// Property: for every variant `FooBar::V(p)`, `FooBar::V(p).locate()` returns the location
//   of that call, the same file and line as a `Location::caller()` read on the call's line.
// Reaches: `Bar` is `FooBar`'s second variant, so its call passes the walk's first step.
#[test]
fn caller_location_passes_through_the_walk() {
    let here = Location::caller();
    let (foo, bar) = (FooBar::Foo(Foo).locate(), FooBar::Bar(Bar).locate());

    for (location, variant) in [(foo, "Foo"), (bar, "Bar")] {
        assert_eq!(
            location.file(),
            here.file(),
            "the file of the call on {variant}"
        );
        assert_eq!(
            location.line(),
            here.line() + 1,
            "the line of the call on {variant}"
        );
    }
}
