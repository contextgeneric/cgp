//! Dispatch on the receiver of a generic trait, `CanCall<T>`, where one payload's provider adds its
//! own bound on `T`.
//!
//! The component form differs here: a direct `impl<T: Display> CanCall<T> for Foo` conflicts with
//! the consumer trait's blanket impl (`E0119`), since a downstream type for `T` could make
//! `Foo: Caller<Foo, T>` hold. Each payload therefore takes its behavior from a provider wired on
//! the payload, as a CGP context would.
//!
//! Ported from `auto_dispatch/generics.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use core::fmt::Display;

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall<T> {
    fn call_a(#[dispatch] &self, a: u64, b: &T) -> String;

    fn call_b(#[dispatch] self, a: u64, b: &mut T) -> &str;
}

#[cgp_impl(new CallFoo)]
impl<T: Display> Caller<T> for Foo {
    fn call_a(&self, a: u64, b: &T) -> String {
        format!("foo {a} {b}")
    }

    fn call_b(self, _a: u64, _b: &mut T) -> &str {
        "foo"
    }
}

#[cgp_impl(new CallBar)]
impl<T> Caller<T> for Bar {
    fn call_a(&self, a: u64, _b: &T) -> String {
        format!("bar {a}")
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

// Property: for all `T`, variants `V(p)`, and arguments, `FooBar::V(p).m(a, b)` equals `p.m(a, b)`,
//   for `T = String`, which satisfies `Foo`'s `T: Display`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Foo` takes `call_a`, which formats `b`, and `Bar` takes `call_b`, which returns a
//   borrow of the payload's own text.
#[test]
fn dispatch_a_generic_trait_on_the_receiver() {
    let extra = "extra".to_owned();
    assert_eq!(FooBar::Foo(Foo).call_a(1, &extra), Foo.call_a(1, &extra));
    assert_eq!(FooBar::Bar(Bar).call_b(1, &mut extra.clone()), "bar");
}
