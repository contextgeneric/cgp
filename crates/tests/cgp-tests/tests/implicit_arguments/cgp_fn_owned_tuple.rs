//! `#[cgp_fn]` with an owned, non-path `#[implicit]` argument (a tuple).
//!
//! Owned implicit arguments are read by value through `CopyField` and copied
//! regardless of their shape — a tuple, an array, or a plain path type all name
//! a `Value = T` field.
//! This pins that a tuple field is accepted rather than rejected.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md and
//! cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn origin_distance(&self, #[implicit] point: (f64, f64)) -> f64 {
        (point.0 * point.0 + point.1 * point.1).sqrt()
    }

    expand_origin_distance(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `origin_distance` operation.
        pub trait OriginDistance {
            ///The `origin_distance` operation.
            fn origin_distance(&self) -> f64;
        }
        impl<__Context__> OriginDistance for __Context__
        where
            CopyField: ValueGetter<
                Self,
                Symbol<5, Chars<'p', Chars<'o', Chars<'i', Chars<'n', Chars<'t', Nil>>>>>>,
                Value = (f64, f64),
            >,
        {
            fn origin_distance(&self) -> f64 {
                let point: (f64, f64) = <CopyField as ValueGetter<
                    Self,
                    Symbol<5, Chars<'p', Chars<'o', Chars<'i', Chars<'n', Chars<'t', Nil>>>>>>,
                >>::get_value(self, ::core::marker::PhantomData);
                (point.0 * point.0 + point.1 * point.1).sqrt()
            }
        }
        ")
    }
}

#[derive(HasField)]
pub struct Location {
    pub point: (f64, f64),
}

// Property: for all contexts with a field `point: (f64, f64)`, a bare owned
// `#[implicit] point: (f64, f64)` binds a copy equal to the field.
#[test]
fn test_origin_distance() {
    let location = Location { point: (3.0, 4.0) };

    assert_eq!(location.origin_distance(), 5.0);
}
