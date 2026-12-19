//! `#[cgp_auto_dispatch]` in a module that imports the extractor traits the walk calls,
//! and a trait whose method `dispatch` every type implements.
//!
//! The walk calls `ExtractField::extract_field`, the extractor constructors such as
//! `HasExtractorRef::extractor_ref`, and its own `dispatch` by qualified paths, so the
//! imports below leave each call unambiguous, for a synchronous method with an argument
//! and for an async `&self` method, both dispatched over `FooBar`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

// Only their presence in scope matters: each names a method or a trait that the walk's
// calls use.
#[allow(unused_imports)]
use cgp::core::field::traits::{ExtractField, HasExtractorRef};
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

/// A trait in scope with a method named like the walk's, implemented for every type.
pub trait CanDispatch {
    fn dispatch(&self) -> u8;
}

impl<T> CanDispatch for T {
    fn dispatch(&self) -> u8 {
        0
    }
}

#[cgp_auto_dispatch]
pub trait CanGreet {
    fn greet(&self, name: &str) -> String;
}

impl CanGreet for Foo {
    fn greet(&self, name: &str) -> String {
        format!("foo greets {name}")
    }
}

impl CanGreet for Bar {
    fn greet(&self, name: &str) -> String {
        format!("bar greets {name}")
    }
}

#[cgp_auto_dispatch]
#[async_trait]
pub trait CanCall {
    async fn call(&self) -> &'static str;
}

impl CanCall for Foo {
    async fn call(&self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    async fn call(&self) -> &'static str {
        "bar"
    }
}

// Concern: a `dispatch` method that every type implements, or the extractor traits in
//   scope, could make one of the walk's calls ambiguous.
// Handled: the walk names each trait it calls by its path, as `<__Rest__ as Walk>::dispatch`
//   and `ExtractField::extract_field`.
// Property: for all variants `FooBar::V(p)`, each method on `FooBar::V(p)` returns what it
//   returns on `p`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn walk_calls_stay_unambiguous_beside_imported_traits() {
    assert_eq!(
        FooBar::Foo(Foo).greet("ann"),
        "foo greets ann",
        "greet on Foo"
    );
    assert_eq!(
        FooBar::Bar(Bar).greet("ann"),
        "bar greets ann",
        "greet on Bar"
    );
    assert_eq!(block_on(FooBar::Foo(Foo).call()), "foo", "call on Foo");
    assert_eq!(block_on(FooBar::Bar(Bar).call()), "bar", "call on Bar");
    assert_eq!(FooBar::Foo(Foo).dispatch(), 0, "the local trait's method");
}
