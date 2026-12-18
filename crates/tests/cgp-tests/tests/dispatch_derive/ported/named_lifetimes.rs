//! Dispatch methods whose signatures name lifetimes: a named receiver lifetime the return type does
//! not mention, a named receiver beside an elided argument, a trait lifetime parameter, and a
//! named receiver whose lifetime an elided return type takes.
//!
//! Ported from `auto_dispatch/named_lifetimes.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

// `HasName::name` names its receiver's lifetime and elides the return's on purpose, which is the
// shape under test.
#![allow(mismatched_lifetime_syntaxes)]
// Each method names a lifetime that elision could give it, which is the shape under test.
#![allow(clippy::needless_lifetimes)]

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

pub struct Circle {
    pub name: String,
}

pub struct Square {
    pub name: String,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_component(SideCounter)]
#[derive_dispatch]
pub trait HasSides {
    fn sides<'a>(#[dispatch] &'a self) -> u8;
}

#[cgp_component(Lookup)]
#[derive_dispatch]
pub trait CanLookup {
    fn lookup<'a>(#[dispatch] &'a self, key: &str) -> &'a str;
}

#[cgp_component(Prefixer)]
#[derive_dispatch]
pub trait CanPrefix<'a> {
    fn prefix(#[dispatch] &self, prefix: &'a str) -> &'a str;
}

#[cgp_component(NameGetter)]
#[derive_dispatch]
pub trait HasName {
    fn name<'a>(#[dispatch] &'a self) -> &str;
}

impl HasSides for Circle {
    fn sides<'a>(&'a self) -> u8 {
        0
    }
}

impl HasSides for Square {
    fn sides<'a>(&'a self) -> u8 {
        4
    }
}

impl CanLookup for Circle {
    fn lookup<'a>(&'a self, _key: &str) -> &'a str {
        &self.name
    }
}

impl CanLookup for Square {
    fn lookup<'a>(&'a self, _key: &str) -> &'a str {
        &self.name
    }
}

impl<'a> CanPrefix<'a> for Circle {
    fn prefix(&self, prefix: &'a str) -> &'a str {
        prefix
    }
}

impl<'a> CanPrefix<'a> for Square {
    fn prefix(&self, _prefix: &'a str) -> &'a str {
        "square"
    }
}

impl HasName for Circle {
    fn name<'a>(&'a self) -> &str {
        &self.name
    }
}

impl HasName for Square {
    fn name<'a>(&'a self) -> &str {
        &self.name
    }
}

delegate_components! {
    Shape {
        [
            SideCounterComponent,
            LookupComponent,
            PrefixerComponent,
            NameGetterComponent,
        ]: UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Shape` and each method `m`, `Shape::V(p).m(..)` equals
//   `p.m(..)`, with the returned borrow living as long as the signature names.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each method runs on a different variant, and `lookup`'s borrow outlives its key.
#[test]
fn dispatch_methods_with_named_lifetimes() {
    let circle = Shape::Circle(Circle {
        name: "circle".to_owned(),
    });
    let square = Shape::Square(Square {
        name: "square".to_owned(),
    });

    assert_eq!(square.sides(), 4);
    let found = {
        let key = String::from("key");
        circle.lookup(&key)
    };
    assert_eq!(found, "circle");
    assert_eq!(circle.prefix("a"), "a");
    assert_eq!(square.prefix("a"), "square");
    assert_eq!(square.name(), "square");
}
