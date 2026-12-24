//! A trait whose methods mark different receivers, `&self`, `&mut self`, and `self`, dispatched
//! over one enum.
//!
//! Ported from `auto_dispatch/multi_methods.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call_a(#[dispatch] &self, a: u64) -> String;

    fn call_b(#[dispatch] &mut self, a: u64) -> u64;

    fn call_c(#[dispatch] self, a: &u64) -> String;
}

impl CanCall for Foo {
    fn call_a(&self, a: u64) -> String {
        format!("foo {a}")
    }

    fn call_b(&mut self, a: u64) -> u64 {
        a + 100
    }

    fn call_c(self, a: &u64) -> String {
        format!("foo owned {a}")
    }
}

impl CanCall for Bar {
    fn call_a(&self, a: u64) -> String {
        format!("bar {a}")
    }

    fn call_b(&mut self, a: u64) -> u64 {
        a + 200
    }

    fn call_c(self, a: &u64) -> String {
        format!("bar owned {a}")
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

// Property: for every method `m` and all variants `V(p)`, `FooBar::V(p).m(a)` equals `p.m(a)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each method runs on at least one variant, and `call_c` on both, so every walk runs and
//   the owned walk takes its first and its last step.
#[test]
fn dispatch_each_method_by_its_receiver() {
    assert_eq!(FooBar::Foo(Foo).call_a(1), Foo.call_a(1));
    assert_eq!(FooBar::Bar(Bar).call_b(1), Bar.call_b(1));
    assert_eq!(FooBar::Foo(Foo).call_c(&2), "foo owned 2");
    assert_eq!(FooBar::Bar(Bar).call_c(&2), "bar owned 2");
}
