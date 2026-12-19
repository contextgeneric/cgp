//! The future of a dispatched async method is `Send` when each variant's future is,
//! under each receiver form.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[cgp_auto_dispatch]
#[async_trait]
pub trait CanCall {
    async fn call(&self, value: u8) -> u8;

    async fn call_mut(&mut self, value: u8) -> u8;

    async fn into_call(self, value: u8) -> u8;
}

impl CanCall for Foo {
    async fn call(&self, value: u8) -> u8 {
        value
    }

    async fn call_mut(&mut self, value: u8) -> u8 {
        value + 1
    }

    async fn into_call(self, value: u8) -> u8 {
        value + 2
    }
}

impl CanCall for Bar {
    async fn call(&self, value: u8) -> u8 {
        value + 10
    }

    async fn call_mut(&mut self, value: u8) -> u8 {
        value + 11
    }

    async fn into_call(self, value: u8) -> u8 {
        value + 12
    }
}

fn assert_send<T: Send>(value: T) -> T {
    value
}

// Concern: a walk over a borrowed receiver that took the borrow's lifetime as a parameter
//   would keep rustc from proving the dispatched future `Send` (rust-lang issue 100013),
//   though each variant's future is.
// Handled: the async walk takes no lifetime parameter when its signature names the borrow
//   only in the receiver, and reads the payload through `Borrow` or `BorrowMut`, so the
//   future's auto traits follow its body.
// Property (assumed from the walk's lifetime-free form for async methods): for the concrete
//   `FooBar` and each receiver form, the dispatched future is `Send`, and awaiting it gives
//   the payload's result.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value is a local `FooBar`, so each borrow is shorter than `'static`.
#[test]
fn dispatched_futures_are_send() {
    let foo = FooBar::Foo(Foo);
    assert_eq!(block_on(assert_send(foo.call(1))), 1, "`&self` on Foo");

    let mut bar = FooBar::Bar(Bar);
    assert_eq!(
        block_on(assert_send(bar.call_mut(1))),
        12,
        "`&mut self` on Bar"
    );

    assert_eq!(
        block_on(assert_send(FooBar::Bar(Bar).into_call(1))),
        13,
        "`self` on Bar"
    );
}
