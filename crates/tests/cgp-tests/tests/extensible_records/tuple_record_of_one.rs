//! A tuple struct with one field works in every operation that walks a record's fields, as one with
//! two fields does: as a source of `build_from`, in the optional builder, and in
//! `transform_map_fields`.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_has_fields.md.

use core::marker::PhantomData;

use cgp::core::field::impls::{CanBuildFrom, IsPresent};
use cgp::core::field::traits::{
    BuildField, FinalizeBuild, HasBuilder, IntoBuilder, TransformMap, TransformMapFields,
};
use cgp::core::field::types::Index;
use cgp::extra::field::impls::{CanFinalizeWithDefault, HasOptionalBuilder, SetOptional};
use cgp::prelude::*;

#[derive(Debug, Eq, PartialEq, CgpData)]
pub struct One(pub u8);

#[derive(Debug, Eq, PartialEq, CgpData)]
pub struct Two(pub u8, pub u16);

#[test]
fn it_is_a_source_of_build_from() {
    let two = Two::builder()
        .build_from(One(1))
        .build_field(PhantomData::<Index<1>>, 2)
        .finalize_build();

    assert_eq!(two, Two(1, 2));
}

#[test]
fn its_missing_field_takes_the_default() {
    assert_eq!(One::builder().finalize_with_default(), One(0));

    let builder = One::optional_builder().set(PhantomData::<Index<0>>, 3);
    assert_eq!(builder.finalize_with_default(), One(3));
}

pub struct Double;

impl TransformMap<IsPresent, IsPresent, u8> for Double {
    fn transform_mapped(value: u8) -> u8 {
        value * 2
    }
}

#[test]
fn its_field_is_transformed() {
    let doubled =
        TransformMapFields::<Double, IsPresent>::transform_map_fields(One(4).into_builder());

    assert_eq!(doubled.finalize_build(), One(8));
}
