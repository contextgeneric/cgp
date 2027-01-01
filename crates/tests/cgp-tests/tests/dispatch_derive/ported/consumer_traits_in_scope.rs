//! A dispatching component in a module that imports the computer consumer and provider traits,
//! which would make an unqualified `compute` call ambiguous; the generated calls name each trait.
//!
//! Ported from `auto_dispatch/consumer_traits_in_scope.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

// Only their presence in scope matters.
use cgp::core::component::UseDispatch;
#[allow(unused_imports)]
use cgp::extra::handler::{AsyncComputer, CanCompute, CanComputeAsync, Computer};
use cgp::prelude::*;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Greeter)]
#[derive_dispatch]
pub trait CanGreet {
    fn greet(#[dispatch] &self, name: &str) -> String;
}

impl CanGreet for Foo {
    fn greet(&self, name: &str) -> String {
        format!("foo greets {name}")
    }
}

impl CanGreet for Bar {
    fn greet(&self, name: &str) -> String {
        format!("bar greets {name}")
    }
}

#[async_trait]
#[cgp_component(Caller)]
#[derive_dispatch]
pub trait CanCall {
    async fn call(#[dispatch] &self) -> &'static str;
}

impl CanCall for Foo {
    async fn call(&self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    async fn call(&self) -> &'static str {
        "bar"
    }
}

delegate_components! {
    FooBar {
        [GreeterComponent, CallerComponent]: UseDispatch,
    }
}

// Property: for all variants `V(p)`, `FooBar::V(p).greet(n)` equals `p.greet(n)`, and awaiting
//   `call` gives what `p.call` gives.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: a sync method with an argument and an async one, each on a different variant.
#[test]
fn dispatch_with_the_computer_traits_in_scope() {
    assert_eq!(FooBar::Bar(Bar).greet("ann"), Bar.greet("ann"));
    assert_eq!(block_on(FooBar::Foo(Foo).call()), "foo");
}
