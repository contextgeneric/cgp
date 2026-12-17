//! Dispatch on a `&mut self` receiver with no other arguments.
//!
//! Ported from `auto_dispatch/self_mut_only.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call(#[dispatch] &mut self) -> &'static str;
}

impl CanCall for Foo {
    fn call(&mut self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&mut self) -> &'static str {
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

// Property: for all variants `V(p)` of `FooBar`, `FooBar::V(p).call()` equals `p.call()`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk takes its first and its last step; the
//   expected value is the payload's own call, which bypasses `UseDispatch`.
#[test]
fn dispatch_on_a_mut_receiver() {
    assert_eq!(FooBar::Foo(Foo).call(), Foo.call());
    assert_eq!(FooBar::Bar(Bar).call(), "bar");
}
