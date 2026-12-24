//! Dispatch on a `&self` receiver with extra by-value arguments, which pass to the payload's call
//! unchanged.
//!
//! Ported from `auto_dispatch/multi_args.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call(#[dispatch] &self, a: u64, b: bool) -> String;
}

impl CanCall for Foo {
    fn call(&self, a: u64, b: bool) -> String {
        format!("foo {a} {b}")
    }
}

impl CanCall for Bar {
    fn call(&self, a: u64, b: bool) -> String {
        format!("bar {a} {b}")
    }
}

delegate_components! {
    FooBar {
        CallerComponent: UseDispatch,
    }
}

check_components! {
    FooBar {
        CallerComponent,
    }
}

// Property: for all variants `V(p)` and all `a`, `b`, `FooBar::V(p).call(a, b)` equals
//   `p.call(a, b)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the arguments take distinct values that each payload's call returns, so a swapped or
//   dropped argument changes the result; each value holds a different variant.
#[test]
fn dispatch_forwards_by_value_arguments() {
    assert_eq!(FooBar::Foo(Foo).call(42, true), Foo.call(42, true));
    assert_eq!(FooBar::Bar(Bar).call(7, false), "bar 7 false");
}
