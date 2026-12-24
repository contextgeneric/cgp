//! Dispatch on the receiver of a method with a default body, where one payload keeps the default
//! and another overrides it.
//!
//! Ported from `auto_dispatch/default_method.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use super::types::{Bar, Foo, FooBar};

#[cgp_component(Describer)]
#[derive_dispatch]
pub trait CanDescribe {
    fn describe(#[dispatch] &self) -> String {
        "default".to_owned()
    }
}

impl CanDescribe for Foo {}

impl CanDescribe for Bar {
    fn describe(&self) -> String {
        "bar".to_owned()
    }
}

delegate_components! {
    FooBar {
        DescriberComponent: UseDispatch,
    }
}

check_components! {
    FooBar {
        DescriberComponent,
    }
}

// Property: for all variants `V(p)`, `FooBar::V(p).describe()` equals `p.describe()`, whichever
//   body the payload uses.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Foo` keeps the default body and `Bar` overrides it, so a walk that ran the default on
//   the enum would answer `"default"` for `Bar`.
#[test]
fn dispatch_reaches_the_payloads_body_or_default() {
    assert_eq!(FooBar::Foo(Foo).describe(), Foo.describe());
    assert_eq!(FooBar::Foo(Foo).describe(), "default");
    assert_eq!(FooBar::Bar(Bar).describe(), "bar");
}
