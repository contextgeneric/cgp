//! Dispatch on the receiver of a generic `#[async_trait]` trait, `CanCall<T>`, that mixes an async
//! and a sync method, where one payload's provider adds its own bound on `T`.
//!
//! The component form differs as in `generics.rs`: a direct `impl<T: Display> CanCall<T> for Foo`
//! conflicts with the consumer trait's blanket impl, so each payload takes its behavior from a
//! provider wired on the payload.
//!
//! Ported from `auto_dispatch/async_generics.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use core::fmt::Display;

use cgp::core::component::UseDispatch;
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[async_trait]
#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall<T> {
    async fn call_a(#[dispatch] &self, a: u64, b: &T) -> String;

    fn call_b(#[dispatch] self, a: u64, b: &mut T) -> &str;
}

#[cgp_impl(new CallFoo)]
impl<T: Display> Caller<T> for Foo {
    async fn call_a(&self, _a: u64, b: &T) -> String {
        format!("foo-{b}")
    }

    fn call_b(self, _a: u64, _b: &mut T) -> &str {
        "foo"
    }
}

#[cgp_impl(new CallBar)]
impl<T> Caller<T> for Bar {
    async fn call_a(&self, _a: u64, _b: &T) -> String {
        "bar".to_owned()
    }

    fn call_b(self, _a: u64, _b: &mut T) -> &str {
        "bar"
    }
}

delegate_components! {
    Foo {
        CallerComponent: CallFoo,
    }
}

delegate_components! {
    Bar {
        CallerComponent: CallBar,
    }
}

delegate_components! {
    FooBar {
        CallerComponent: UseDispatch,
    }
}

check_components! {
    FooBar {
        CallerComponent: String,
    }
}

// Property: for `T = String` and all variants `V(p)`, awaiting `FooBar::V(p).call_a(a, b)` gives
//   what awaiting `p.call_a(a, b)` gives, and `call_b` returns what `p.call_b` returns.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `call_a` goes through the async walk and `call_b` through the sync one, on different
//   variants.
#[test]
fn dispatch_a_generic_async_trait_on_the_receiver() {
    let extra = "extra".to_owned();
    assert_eq!(
        block_on(FooBar::Foo(Foo).call_a(42, &extra)),
        block_on(Foo.call_a(42, &extra))
    );
    assert_eq!(block_on(FooBar::Foo(Foo).call_a(42, &extra)), "foo-extra");
    assert_eq!(FooBar::Bar(Bar).call_b(1, &mut extra.clone()), "bar");
}
