//! `#[cgp_fn]` with arguments written as patterns: a `mut` argument and a tuple pattern.
//!
//! The trait declares the method without the patterns that Rust denies in a method without a
//! body: it drops a binding's `mut` and writes `_` for a tuple pattern. The impl keeps both, so the
//! body can change its own copy of an argument and bind the parts of a tuple.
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

#[cgp_fn]
pub fn span_length(&self, #[implicit] step: u32, (start, end): (u32, u32)) -> u32 {
    (end - start) / step
}

// Concern: a tuple pattern copied into the trait's declaration failed with `E0642`.
// Handled: the trait's declaration takes `_` in its place, and the impl keeps the pattern.
// Property: for all step > 0 and start <= end, span_length returns (end - start) / step.
// Reaches: the body reads `start` and `end`, which only the impl's pattern binds.
#[test]
fn tuple_pattern_argument_reaches_the_body() {
    let counter = Counter { step: 2 };

    assert_eq!(
        counter.span_length((3, 11)),
        4,
        "the span from 3 to 11 holds four steps of 2"
    );
}
