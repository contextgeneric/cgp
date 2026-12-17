//! `#[cgp_fn]` with a `mut` argument.
//!
//! The trait declares the method without the argument's `mut`, which Rust denies in a method
//! without a body, while the impl keeps it, so the body can change its own copy of the argument.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md.

use cgp::prelude::*;

#[cgp_fn]
pub fn count_down(&self, #[implicit] step: u32, mut remaining: u32) -> u32 {
    let mut steps = 0;
    while remaining > 0 {
        remaining = remaining.saturating_sub(step);
        steps += 1;
    }
    steps
}

#[derive(HasField)]
pub struct Counter {
    pub step: u32,
}

// Concern: `#[cgp_fn]` copied the signature into the trait, so a `mut` argument failed with
//   "patterns aren't allowed in functions without bodies".
// Handled: the trait's declaration drops the `mut`, and the impl keeps it.
// Property: for all step > 0 and remaining, count_down returns remaining.div_ceil(step).
// Reaches: the body reassigns `remaining`, which needs the `mut` the impl keeps.
#[test]
fn mut_argument_reaches_the_body() {
    let counter = Counter { step: 3 };

    assert_eq!(
        counter.count_down(10),
        4,
        "10 counts down by 3 in four steps"
    );
    assert_eq!(counter.count_down(0), 0, "nothing remains to count");
}
