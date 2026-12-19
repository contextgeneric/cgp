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
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its call passes the walk's first step.
#[test]
fn caller_location_passes_through_the_walk() {
    // Each call and the `line!()` beside it share a line, whatever the formatting.
    let (foo, foo_line) = (FooBar::Foo(Foo).locate(), line!());
    let (bar, bar_line) = (FooBar::Bar(Bar).locate(), line!());

    for (location, line, variant) in [(foo, foo_line, "Foo"), (bar, bar_line, "Bar")] {
        assert_eq!(location.file(), file!(), "the file on {variant}");
        assert_eq!(location.line(), line, "the line on {variant}");
    }
}
