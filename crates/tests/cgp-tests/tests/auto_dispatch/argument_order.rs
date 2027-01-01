//! The arguments after the receiver reach the payload in their order, through every step
//! of the walk, under each receiver form.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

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
pub trait CanPick {
    fn pick(&self, first: u8, second: u8) -> (u8, u8, u8);

    fn pick_mut(&mut self, first: u8, second: u8) -> (u8, u8, u8);

    fn into_pick(self, first: u8, second: u8) -> (u8, u8, u8);
}

macro_rules! impl_can_pick {
    ($payload:ty, $id:literal) => {
        impl CanPick for $payload {
            fn pick(&self, first: u8, second: u8) -> (u8, u8, u8) {
                ($id, first, second)
            }

            fn pick_mut(&mut self, first: u8, second: u8) -> (u8, u8, u8) {
                ($id, first, second)
            }

            fn into_pick(self, first: u8, second: u8) -> (u8, u8, u8) {
                ($id, first, second)
            }
        }
    };
}

impl_can_pick!(First, 1);
impl_can_pick!(Middle, 2);
impl_can_pick!(Last, 3);

// Concern: the walk renames the arguments by position, so it could pass two arguments of
//   one type in the wrong order, or lose them on a step that misses.
// Handled: each walk step passes `__arg_1__` and `__arg_2__` on in their positions, to the
//   payload's call on a match and to the rest of the walk on a miss.
// Property: for all values `v` and arguments `a`, `b`, each form `m` gives
//   `v.m(a, b) == p.m(a, b)` for the payload `p` that `v` holds.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the value sits in the last variant, so the arguments pass through two missed
//   steps; the arguments share a type and have distinct values, so a swap changes the result.
#[test]
fn arguments_reach_the_last_variant_in_their_order() {
    assert_eq!(Three::Last(Last).pick(4, 5), (3, 4, 5), "`&self`");
    assert_eq!(Three::Last(Last).pick_mut(4, 5), (3, 4, 5), "`&mut self`");
    assert_eq!(Three::Last(Last).into_pick(4, 5), (3, 4, 5), "`self`");
    assert_eq!(
        Three::Middle(Middle).pick(4, 5),
        (2, 4, 5),
        "`&self` in the middle"
    );
}
