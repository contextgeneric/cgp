//! The shared `UseDispatch` is called by name through the provider trait, alone and with a named
//! inner provider.
//!
//! The component form differs here. `#[cgp_auto_dispatch]` generates no provider to call by name,
//! so the `auto_dispatch` target has no case of this name, while `#[derive_dispatch]` uses the
//! shared `UseDispatch`. A test calls `UseDispatch<Inner>` through the provider trait, and its
//! `Inner` names the provider each payload gets, here `CallByName`, in place of the payload's own
//! wiring.
//!
//! Ported from the `auto_dispatch` target's former `computer_by_name.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    fn call(#[dispatch] &self) -> &'static str;
}

impl CanCall for Foo {
    fn call(&self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&self) -> &'static str {
        "bar"
    }
}

#[cgp_new_provider]
impl<Context> Caller<Context> for CallByName {
    fn call(_context: &Context) -> &'static str {
        "by name"
    }
}

// Property: for all variants `V(p)`, `<UseDispatch as Caller<FooBar>>::call(&FooBar::V(p))` equals
//   `p.call()`, and `UseDispatch<CallByName>` answers what `CallByName` answers for every variant.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the calls name the provider trait without any wiring on `FooBar`, and each value holds
//   a different variant.
#[test]
fn dispatch_through_the_provider_by_name() {
    assert_eq!(
        <UseDispatch as Caller<FooBar>>::call(&FooBar::Bar(Bar)),
        Bar.call()
    );
    assert_eq!(
        <UseDispatch as Caller<FooBar>>::call(&FooBar::Foo(Foo)),
        "foo"
    );
    assert_eq!(
        <UseDispatch<CallByName> as Caller<FooBar>>::call(&FooBar::Foo(Foo)),
        "by name"
    );
}
