//! One unit test per file. Each file is self-contained: it defines its own
//! record types, builders, and context wiring at module scope so that the
//! type-level machinery of one test never leaks into another.

// `#[derive(CgpData)]` on structs (this concept owns the derive's expansion):
// the full record spine — field access, field lists, and the extensible builder.
pub mod generic_record;
pub mod optional_builder;
pub mod person_record;
pub mod point_cast;
pub mod record_derive;
pub mod record_empty;
pub mod record_lifetime;
pub mod transform_map_fields;
pub mod tuple_record;

// The individual record derives, each on its own: `#[derive(BuildField)]` for
// the builder slice alone, and `#[derive(CgpRecord)]` for the struct-only face
// of `#[derive(CgpData)]`.
pub mod build_field_derive;
pub mod cgp_record_derive;

// The partial records' wiring: every provider wired on a `CgpData` or `CgpRecord`
// record serves its `__Partial…` records, through the forwarding impls the derives emit.
pub mod partial_record_wiring;

// Behavioral record building: assembling a record from other records and from
// handler pipelines. These reuse `#[derive(CgpData)]` as plain scaffolding —
// the derive expansion is already pinned by `record_derive`.
pub mod merged_outputs_table;
pub mod record_build_from;
pub mod record_build_with_handlers;
pub mod tuple_record_of_one;

// The type-level operation on a field list: re-marking each entry.
pub mod map_fields;

// The value-level `product!` macro: building a `Cons`/`Nil` value from expression
// items, whose type is the matching `Product!`.
pub mod product_value;

// `#[derive(HasFields)]` on structs (this concept owns the derive's expansion):
// deriving only the field list, across named/tuple/generic/lifetime shapes.
pub mod struct_generic;
pub mod struct_generic_lifetime;
pub mod struct_single_named_field;
pub mod struct_single_unnamed_field;
pub mod struct_tuple_fields;
pub mod struct_two_named_fields;
pub mod struct_unit_field;

// Regression: an `Into` bound of the author's, which the conversions of
// `#[derive(HasFields)]` must not use. The expansion is pinned above.
pub mod into_bound;
