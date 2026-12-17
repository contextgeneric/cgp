//! Dispatch on a `&'a mut self` receiver with an argument borrowed for `'a` and a borrow returned
//! for `'a`.
//!
//! Ported from `auto_dispatch/multi_args_ref.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call<'a>(#[dispatch] &'a mut self, a: &'a u64, b: bool) -> &'a str;
}

impl CanCall for Foo {
    fn call<'a>(&'a mut self, _a: &'a u64, b: bool) -> &'a str {
        if b { "foo" } else { "oof" }
    }
}

impl CanCall for Bar {
    fn call<'a>(&'a mut self, _a: &'a u64, _b: bool) -> &'a str {
        "bar"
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

// Property: for all variants `V(p)`, `FooBar::V(p).call(a, b)` equals `p.call(a, b)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk takes its first and its last step; the
//   expected value is the payload's own call, which bypasses `UseDispatch`.
#[test]
fn dispatch_with_named_lifetimes_on_a_mut_receiver() {
    assert_eq!(FooBar::Foo(Foo).call(&42, false), Foo.call(&42, false));
    assert_eq!(FooBar::Bar(Bar).call(&42, true), "bar");
}
