//! Dispatch on a `&mut self` receiver of an `#[async_trait]` method.
//!
//! Ported from `auto_dispatch/async_self_mut_only.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[async_trait]
#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    async fn call(#[dispatch] &mut self) -> &'static str;
}

impl CanCall for Foo {
    async fn call(&mut self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    async fn call(&mut self) -> &'static str {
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
fn dispatch_awaits_async_self_mut_only() {
    assert_eq!(block_on(FooBar::Foo(Foo).call()), block_on(Foo.call()));
    assert_eq!(block_on(FooBar::Bar(Bar).call()), "bar");
}
