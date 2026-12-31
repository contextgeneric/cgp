//! `transform_map_fields` moves every field of a partial record from one marker to another, here to
//! a marker of the program's own.
//!
//! See cgp-knowledge-base/cgp/reference/traits/map_type.md.

use cgp::core::field::impls::IsPresent;
use cgp::core::field::traits::{
    FinalizeBuild, IntoBuilder, MapType, TransformMap, TransformMapFields,
};
use cgp::prelude::*;

#[derive(BuildField, HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

/// Stores each field with the number of times it was moved.
pub struct IsCounted;

impl MapType for IsCounted {
    type Map<T> = (T, u32);
}

pub struct Count;

impl<T> TransformMap<IsPresent, IsCounted, T> for Count {
    fn transform_mapped(value: T) -> (T, u32) {
        (value, 1)
    }
}

impl<T> TransformMap<IsCounted, IsPresent, T> for Count {
    fn transform_mapped((value, count): (T, u32)) -> T {
        assert_eq!(count, 1, "each field is moved once");
        value
    }
}

// Property: for all records, `transform_map_fields` moves every field to the target marker once,
// and each value stays in its field.
#[test]
fn every_field_moves_to_the_marker_and_back() {
    let person = Person {
        name: "Alice".to_owned(),
        age: 30,
    };

    let counted: __PartialPerson<IsCounted, IsCounted> =
        TransformMapFields::<Count, IsCounted>::transform_map_fields(person.into_builder());
    assert_eq!(counted.name, ("Alice".to_owned(), 1));
    assert_eq!(counted.age, (30, 1));

    let person: __PartialPerson<IsPresent, IsPresent> =
        TransformMapFields::<Count, IsPresent>::transform_map_fields(counted);
    let person = person.finalize_build();
    assert_eq!((person.name.as_str(), person.age), ("Alice", 30));
}
