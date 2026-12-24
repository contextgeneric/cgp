//! Dispatch on a `&'a self` receiver whose returned borrow names `'a`.
//!
//! Ported from `auto_dispatch/self_ref_return_explicit_ref.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

// `call` names the receiver's lifetime that its return takes, which is the shape under test.
#![allow(clippy::needless_lifetimes)]

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call<'a>(#[dispatch] &'a self) -> &'a str;
}

impl CanCall for Foo {
    fn call<'a>(&'a self) -> &'a str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call<'a>(&'a self) -> &'a str {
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
fn dispatch_returns_a_named_borrow() {
    assert_eq!(FooBar::Foo(Foo).call(), Foo.call());
    assert_eq!(FooBar::Bar(Bar).call(), "bar");
}
