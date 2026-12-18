//! Dispatch on a by-value `self` receiver of an `#[async_trait]` method with a `&mut` argument
//! and a borrow returned from it.
//!
//! Ported from `auto_dispatch/async_multi_args_owned_self.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

// `call` names the lifetime its argument and its return share, which is the shape under test.
#![allow(clippy::needless_lifetimes)]

use cgp::core::component::UseDispatch;
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[async_trait]
#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    async fn call<'a>(#[dispatch] self, a: &'a mut u64, b: bool) -> &'a str;
}

impl CanCall for Foo {
    async fn call<'a>(self, a: &'a mut u64, b: bool) -> &'a str {
        *a += 1;
        if b { "foo" } else { "oof" }
    }
}

impl CanCall for Bar {
    async fn call<'a>(self, a: &'a mut u64, b: bool) -> &'a str {
        *a += 2;
        let _ = b;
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

// Property: for all variants `V(p)`, awaiting `FooBar::V(p).call(a, b)` returns what awaiting
//   `p.call(a, b)` returns and leaves `*a` as that call does.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method is rewritten by `#[async_trait]` before `#[derive_dispatch]` sees it, so
//   the walk returns a future; each value holds a different variant.
#[test]
fn dispatch_awaits_async_multi_args_owned_self() {
    let mut count = 0;
    assert_eq!(block_on(FooBar::Foo(Foo).call(&mut count, false)), "oof");
    assert_eq!(block_on(FooBar::Bar(Bar).call(&mut count, true)), "bar");
    assert_eq!(
        count, 3,
        "each payload's call changed the borrowed argument"
    );
}
