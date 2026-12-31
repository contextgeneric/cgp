//! `#[derive(HasFields)]` on an enum whose type parameter has an `Into` bound of the author's.
//!
//! The conversions write the `Field` of each variant and of each field in it themselves, so the
//! bound does not take part in them.
//!
//! See cgp-knowledge-base/cgp/reference/traits/has_fields.md.

use cgp::core::field::traits::{FromFields, ToFields};
use cgp::prelude::*;

#[derive(Clone, Debug, PartialEq, HasFields)]
pub enum Input<T: Into<String>> {
    Text(T),
    Repeated(T, u8),
    Named { text: T },
    Missing,
}

// Property: for all values `v` of a type with `#[derive(HasFields)]`,
//   `from_fields(v.to_fields()) == v`, whatever bounds the type has.
#[test]
fn round_trip_holds_for_each_kind_of_variant() {
    let inputs = [
        Input::Text("a"),
        Input::Repeated("a", 2),
        Input::Named { text: "a" },
        Input::Missing,
    ];

    for input in inputs {
        assert_eq!(Input::from_fields(input.clone().to_fields()), input);
    }
}
