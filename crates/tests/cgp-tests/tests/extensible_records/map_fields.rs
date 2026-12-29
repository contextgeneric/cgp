//! `MapFields` rewrites every entry of a type-level list through a `MapType` marker.
//!
//! It is evaluated by the trait solver, so the assertions below are type equalities rather than
//! runtime comparisons: each `fn` body coerces the computed `Mapped` type to the type that the
//! operation is documented to produce, and the test compiles only if the two are the same type.
//!
//! The operation is defined over *both* spines, so it is exercised over a `Cons`/`Nil` product and
//! an `Either`/`Void` sum, with the same marker applied to each.
//!
//! See cgp-knowledge-base/cgp/reference/traits/map_fields.md.

use cgp::core::field::impls::{IsNothing, IsOptional, IsPresent};
use cgp::core::field::traits::MapFields;
use cgp::core::field::types::{Cons, Either, Nil, Void};
use cgp::prelude::*;

/// `MapFields` leaves a product's length and order alone and rewrites each entry type
/// through the marker's `Map`. `IsPresent` is therefore the identity.
#[test]
fn test_map_fields_over_a_product() {
    type Fields = Product![String, u16, bool];

    fn assert_optional(
        fields: <Fields as MapFields<IsOptional>>::Mapped,
    ) -> Product![Option<String>, Option<u16>, Option<bool>,] {
        fields
    }

    fn assert_nothing(fields: <Fields as MapFields<IsNothing>>::Mapped) -> Product![(), (), ()] {
        fields
    }

    fn assert_present(fields: <Fields as MapFields<IsPresent>>::Mapped) -> Fields {
        fields
    }

    let optional = assert_optional(Cons(
        Some("a".to_owned()),
        Cons(Some(1), Cons(Some(true), Nil)),
    ));
    assert_eq!(optional.0, Some("a".to_owned()));

    let _nothing = assert_nothing(Cons((), Cons((), Cons((), Nil))));
    let present = assert_present(Cons("a".to_owned(), Cons(1, Cons(true, Nil))));
    assert_eq!(present.0, "a");
}

/// Mapping the empty product is the empty product, whatever the marker.
#[test]
fn test_map_fields_over_the_empty_product() {
    fn assert_empty(fields: <Nil as MapFields<IsOptional>>::Mapped) -> Nil {
        fields
    }

    assert_eq!(assert_empty(Nil), Nil);
}

/// The same marker applies over the `Either`/`Void` sum spine, which is what lets one
/// operation produce both a partial record and a partial enum.
#[test]
fn test_map_fields_over_a_sum() {
    type Variants = Sum![String, u16];

    fn assert_optional(
        variants: <Variants as MapFields<IsOptional>>::Mapped,
    ) -> Sum![Option<String>, Option<u16>] {
        variants
    }

    let mapped = assert_optional(Either::Left(Some("a".to_owned())));

    assert_eq!(mapped, Either::Left(Some("a".to_owned())));
}

/// Mapping the empty sum is the empty sum. `Void` is uninhabited, so this is a type-level
/// assertion with no value to build — the function existing is the whole check.
#[allow(dead_code)]
fn assert_map_fields_over_the_empty_sum(variants: <Void as MapFields<IsOptional>>::Mapped) -> Void {
    variants
}
