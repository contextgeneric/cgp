//! Dispatch on a by-value `self` receiver with a `&mut` argument and a borrow returned from it.
//!
//! Ported from `auto_dispatch/multi_args_owned_self.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call(#[dispatch] self, a: &mut u64, b: bool) -> &str;
}

impl CanCall for Foo {
    fn call(self, a: &mut u64, b: bool) -> &str {
        *a += 1;
        if b { "foo" } else { "oof" }
    }
}

impl CanCall for Bar {
    fn call(self, a: &mut u64, _b: bool) -> &str {
        *a += 2;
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

// Property: for all variants `V(p)`, `FooBar::V(p).call(a, b)` returns what `p.call(a, b)` returns
//   and leaves `*a` as that call does.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each variant changes the counter by a different amount, so the final count shows that
//   both payloads received the same borrow.
#[test]
fn dispatch_forwards_a_mut_argument_and_returns_its_borrow() {
    let mut count = 0;
    assert_eq!(FooBar::Foo(Foo).call(&mut count, false), "oof");
    assert_eq!(FooBar::Bar(Bar).call(&mut count, true), "bar");
    assert_eq!(
        count, 3,
        "each payload's call changed the borrowed argument"
    );
}
