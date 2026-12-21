//! `#[derive(FromVariant)]` and `#[derive(CgpVariant)]` reject the enum shapes
//! their codegen cannot lower: a variant with several fields or with named
//! fields, which has no single payload, and (for `CgpVariant`) a non-enum item.
//! A variant with no fields is accepted, with the payload `Nil`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/derive_from_variant.md (Known issues,
//! Tests) and cgp-knowledge-base/cgp/implementation/entrypoints/derive_cgp_variant.md for the
//! user-facing semantics.

use quote::quote;

use super::{assert_macro_rejects, assert_macro_rejects_with};

// Property: a rejected variant's message names the variant, its shape, and the payload struct
//   that fixes it, as `variant_shape_message` in `derive_extractor/utils.rs` documents.
// Reaches: each enum below holds one variant of a rejected shape, beside accepted ones where
//   noted, so the shape check is the step that fails.
const PAIR_MESSAGE: &str = "the variant `Pair` holds 2 unnamed fields, but a variant holds one \
     unnamed field or none; move the fields into a payload struct, as `Pair(Pair)`";

const NAMED_MESSAGE: &str = "the variant `Named` holds named fields, but a variant holds one \
     unnamed field or none; move the fields into a payload struct, as `Named(Named)`";

#[test]
fn rejects_multi_field_variant() {
    // A multi-field tuple variant has more than one payload; the constructor
    // keys a single `Value` per variant, so the shape is refused.
    assert_macro_rejects_with(
        "derive(FromVariant) on a multi-field variant",
        PAIR_MESSAGE,
        || {
            cgp_macro_lib::derive_from_variant(quote!(
                pub enum Shape {
                    Pair(u32, u32),
                }
            ))
        },
    );
}

#[test]
fn rejects_struct_style_variant() {
    // A struct-style variant names its fields; the constructor expects a single
    // unnamed field. An empty struct-style variant, `Named {}`, is accepted.
    assert_macro_rejects_with(
        "derive(FromVariant) on a struct-style variant",
        NAMED_MESSAGE,
        || {
            cgp_macro_lib::derive_from_variant(quote!(
                pub enum Shape {
                    Named { x: u32 },
                }
            ))
        },
    );
}

#[test]
fn extract_field_rejects_struct_style_variant() {
    // The extractor derive shares the constructor's variant-shape check.
    assert_macro_rejects_with(
        "derive(ExtractField) on a struct-style variant",
        NAMED_MESSAGE,
        || {
            cgp_macro_lib::derive_extract_field(quote!(
                pub enum Shape {
                    Circle(Circle),
                    Named { x: u32 },
                }
            ))
        },
    );
}

#[test]
fn cgp_data_rejects_three_field_variant() {
    // `#[derive(CgpData)]` reaches the same check through its variant derives, and the message
    // counts the fields the variant holds.
    assert_macro_rejects_with(
        "derive(CgpData) on a three-field variant",
        "the variant `Triple` holds 3 unnamed fields, but a variant holds one unnamed field or \
         none; move the fields into a payload struct, as `Triple(Triple)`",
        || {
            cgp_macro_lib::derive_cgp_data(quote!(
                pub enum Shape {
                    Circle(Circle),
                    Triple(u32, u32, u32),
                }
            ))
        },
    );
}

#[test]
fn cgp_variant_rejects_non_enum() {
    // `#[derive(CgpVariant)]` parses its input as an enum, so a struct is refused
    // at parse time — the one behavioral difference from `#[derive(CgpData)]`.
    assert_macro_rejects("derive(CgpVariant) on a struct", || {
        cgp_macro_lib::derive_cgp_variant(quote!(
            pub struct NotAnEnum {
                pub field: u32,
            }
        ))
    });
}
