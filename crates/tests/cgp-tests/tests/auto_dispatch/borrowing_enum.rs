//! An enum that borrows a local value, dispatched by a receiver borrowed for a trait
//! lifetime parameter, `&'a self`, which is the walk's fixed lifetime.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Borrowing<'x> {
    Word(Word<'x>),
    Count(Count),
}

pub struct Word<'x>(pub &'x str);
pub struct Count(pub String);

#[cgp_auto_dispatch]
pub trait CanPrefix<'a> {
    fn prefix(&'a self) -> &'a str;
}

impl<'a, 'x> CanPrefix<'a> for Word<'x> {
    fn prefix(&'a self) -> &'a str {
        self.0
    }
}

impl<'a> CanPrefix<'a> for Count {
    fn prefix(&'a self) -> &'a str {
        &self.0
    }
}

// Concern: a borrowed receiver's blanket impl bounds the walk `for<'__a__>`, which rustc
//   proves only for an enum that outlives every lifetime, so an enum that borrows a local
//   value could fail to dispatch.
// Handled: a receiver borrowed for the trait's `'a` is the walk's fixed lifetime: the walk
//   keeps `'a`, and the blanket impl bounds it at `'a` with `__Variants__: 'a`, without a
//   `for<'__a__>` bound.
// Property (assumed from `#[derive_dispatch]`'s receiver form, which the shared walk
//   gives this macro): for all variants `Borrowing::V(p)`, `Borrowing::V(p).prefix() ==
//   p.prefix()`, for a `Borrowing` shorter-lived than `'static`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the word borrows a local `String`, so the enum's lifetime is shorter than
//   `'static`.
#[test]
fn a_borrowing_enum_dispatches_by_a_trait_lifetime() {
    let text = String::from("local");

    assert_eq!(
        Borrowing::Word(Word(&text)).prefix(),
        "local",
        "the first variant"
    );
    assert_eq!(
        Borrowing::Count(Count("count".to_owned())).prefix(),
        "count",
        "the last variant"
    );
}
