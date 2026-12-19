//! The walk reaches every position of the variant list: the one variant of a
//! single-variant enum, and the first, middle, and last variants of a three-variant enum,
//! under each receiver form.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum One {
    Only(First),
}

#[derive(CgpData)]
pub enum Three {
    First(First),
    Middle(Middle),
    Last(Last),
}

pub struct First;
pub struct Middle;
pub struct Last;

#[cgp_auto_dispatch]
pub trait HasId {
    fn id(&self) -> u8;

    fn id_mut(&mut self) -> u8;

    fn into_id(self) -> u8;
}

impl HasId for First {
    fn id(&self) -> u8 {
        1
    }

    fn id_mut(&mut self) -> u8 {
        1
    }

    fn into_id(self) -> u8 {
        1
    }
}

impl HasId for Middle {
    fn id(&self) -> u8 {
        2
    }

    fn id_mut(&mut self) -> u8 {
        2
    }

    fn into_id(self) -> u8 {
        2
    }
}

impl HasId for Last {
    fn id(&self) -> u8 {
        3
    }

    fn id_mut(&mut self) -> u8 {
        3
    }

    fn into_id(self) -> u8 {
        3
    }
}

/// Checks each receiver form on `value`, which holds the payload whose id is `expected`.
fn check_every_form(mut value: impl HasId, expected: u8, position: &str) {
    assert_eq!(value.id(), expected, "`&self` at {position}");
    assert_eq!(value.id_mut(), expected, "`&mut self` at {position}");
    assert_eq!(value.into_id(), expected, "`self` at {position}");
}

// Concern: a walk that stopped before the last variant, or that never reached the `Void`
//   end of a single-variant list, would still pass a test whose value sits first.
// Handled: each `Either` step passes the remainder on, and the `Void` impl ends the walk,
//   whose `FinalizeExtract` call no value can reach.
// Property: for all positions of `V` in the enum `E`, and each receiver form,
//   `E::V(p).m() == p.m()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the four values hold the only, first, middle, and last variants.
#[test]
fn dispatch_reaches_every_variant_position() {
    check_every_form(One::Only(First), 1, "the only variant");
    check_every_form(Three::First(First), 1, "the first variant");
    check_every_form(Three::Middle(Middle), 2, "the middle variant");
    check_every_form(Three::Last(Last), 3, "the last variant");
}
