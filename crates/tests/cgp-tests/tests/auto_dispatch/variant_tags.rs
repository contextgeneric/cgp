//! An enum with two variants of one payload type, so a walk step must match the variant
//! that the value holds by its tag, not by its payload's type.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Pair {
    Left(Side),
    Right(Side),
}

pub struct Side(pub &'static str);

#[cgp_auto_dispatch]
pub trait HasLabel {
    fn label(&self) -> &'static str;

    fn into_label(self) -> &'static str;
}

impl HasLabel for Side {
    fn label(&self) -> &'static str {
        self.0
    }

    fn into_label(self) -> &'static str {
        self.0
    }
}

// Concern: two variants with one payload type both satisfy the walk's bound
//   `__Value__: HasLabel`, so a step keyed by the payload's type would take the first
//   variant for both.
// Handled: each step extracts its variant by the variant's tag through `ExtractField`,
//   so a miss passes the value on to the next variant.
// Property: for both variants `Pair::V(s)`, `Pair::V(s).label() == s.label()` and
//   `Pair::V(s).into_label() == s.into_label()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the two values hold different variants, so the walk takes its first step for
//   `Left` and its second for `Right`.
#[test]
fn dispatch_matches_the_held_variant_by_its_tag() {
    assert_eq!(Pair::Left(Side("left")).label(), "left", "label on Left");
    assert_eq!(
        Pair::Right(Side("right")).label(),
        "right",
        "label on Right"
    );
    assert_eq!(
        Pair::Left(Side("left")).into_label(),
        "left",
        "into_label on Left"
    );
    assert_eq!(
        Pair::Right(Side("right")).into_label(),
        "right",
        "into_label on Right"
    );
}
