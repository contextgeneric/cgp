//! Dispatch on a `&'a mut self` receiver of an `#[async_trait]` method with an argument and a
//! returned borrow, both for `'a`.
//!
//! Ported from `auto_dispatch/async_multi_args_ref.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[async_trait]
#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    async fn call<'a>(#[dispatch] &'a mut self, a: &'a u64, b: bool) -> &'a str;
}

impl CanCall for Foo {
    async fn call<'a>(&'a mut self, a: &'a u64, b: bool) -> &'a str {
        let _ = (a, b);
        "foo"
    }
}

impl CanCall for Bar {
    async fn call<'a>(&'a mut self, a: &'a u64, b: bool) -> &'a str {
        let _ = (a, b);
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

// Property: for all variants `V(p)` of `FooBar`, awaiting `FooBar::V(p).call(..)` gives what
//   awaiting `p.call(..)` gives.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method is rewritten by `#[async_trait]` before `#[derive_dispatch]` sees it, so
//   the walk returns a future; each value holds a different variant.
#[test]
fn dispatch_awaits_async_multi_args_ref() {
    assert_eq!(
        block_on(FooBar::Foo(Foo).call(&42, true)),
        block_on(Foo.call(&42, true))
    );
    assert_eq!(block_on(FooBar::Bar(Bar).call(&42, true)), "bar");
}
