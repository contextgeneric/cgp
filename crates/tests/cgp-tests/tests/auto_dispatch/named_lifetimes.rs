//! Dispatch methods whose signatures name lifetimes.
//!
//! A method's own lifetime on its receiver becomes the walk's `'__a__`, which the
//! blanket impl quantifies with `for<'__a__>`. A trait lifetime parameter stays a
//! parameter of the walk and of the blanket impl, which declares it, so the walk never
//! quantifies it; `borrowing_enum.rs` covers one on the receiver, the walk's fixed case.
//! Each trait here needs one of those cases: a named receiver lifetime the return type
//! does not mention, a named receiver beside an elided argument, a trait lifetime
//! parameter named in an argument and the return, a trait lifetime parameter with a bound
//! that its method's types need, and a named receiver whose lifetime an elided return type
//! takes.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

// `HasName::name` names its receiver's lifetime and elides the return's on
// purpose, which is the shape under test.
#![allow(mismatched_lifetime_syntaxes)]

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

#[cgp_auto_dispatch]
pub trait HasSides {
    fn sides<'a>(&'a self) -> u8;
}

#[cgp_auto_dispatch]
pub trait CanLookup {
    fn lookup<'a>(&'a self, key: &str) -> &'a str;
}

#[cgp_auto_dispatch]
pub trait CanPrefix<'a> {
    fn prefix(&self, prefix: &'a str) -> &'a str;
}

#[cgp_auto_dispatch]
pub trait CanJoin<'a, 'b: 'a> {
    fn join(&self, text: &'a &'b str) -> &'a str;
}

#[cgp_auto_dispatch]
pub trait HasName {
    fn name<'a>(&'a self) -> &str;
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

impl<'a, 'b: 'a> CanJoin<'a, 'b> for Circle {
    fn join(&self, text: &'a &'b str) -> &'a str {
        text
    }
}

impl<'a, 'b: 'a> CanJoin<'a, 'b> for Square {
    fn join(&self, _text: &'a &'b str) -> &'a str {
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

// Property: for all variants `Shape::V(p)`, each method on `Shape::V(p)` returns what it
//   returns on `p`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
//   `&'a &'b str` in the walk's `join` is well formed only with the bound of `CanJoin`.
#[test]
fn named_lifetimes_dispatch_to_each_variant() {
    let circle = Shape::Circle(Circle {
        name: "circle".to_owned(),
    });
    let square = Shape::Square(Square {
        name: "square".to_owned(),
    });

    assert_eq!(circle.sides(), 0, "sides on Circle");
    assert_eq!(square.sides(), 4, "sides on Square");
    assert_eq!(circle.lookup("key"), "circle", "lookup on Circle");
    assert_eq!(square.lookup("key"), "square", "lookup on Square");
    assert_eq!(circle.prefix("a"), "a", "prefix on Circle");
    assert_eq!(square.prefix("a"), "square", "prefix on Square");
    assert_eq!(circle.join(&"a"), "a", "join on Circle");
    assert_eq!(square.join(&"a"), "square", "join on Square");
    assert_eq!(circle.name(), "circle", "name on Circle");
    assert_eq!(square.name(), "square", "name on Square");
}
