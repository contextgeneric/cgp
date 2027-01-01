//! Dispatch on a `&self` receiver whose returned borrow has an elided lifetime.
//!
//! Ported from `auto_dispatch/self_ref_return_implicit_ref.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call(#[dispatch] &self) -> &str;
}

impl CanCall for Foo {
    fn call(&self) -> &str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&self) -> &str {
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

// Property: for all variants `V(p)`, `FooBar::V(p).call()` equals `p.call()`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk takes its first and its last step; the
//   expected value is the payload's own call, which bypasses `UseDispatch`.
#[test]
fn dispatch_returns_an_elided_borrow() {
    assert_eq!(FooBar::Foo(Foo).call(), Foo.call());
    assert_eq!(FooBar::Bar(Bar).call(), "bar");
}
