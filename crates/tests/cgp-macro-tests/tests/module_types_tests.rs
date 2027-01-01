//! Entrypoint for the unit tests of `#[cgp_module]`'s module types: `collect_type_mentions`, which
//! reads the abstract-type aliases, `#[generics]` parameters, `Self`, and module types a module
//! type's body names; `infer_module_type_params`, which gives each module type its parameters by a
//! fixed point over those mentions; `capture_module_generics`, which gives every type of a generic
//! module every module generic; `inner_item`, `plain_item`, and `context_alias`, which emit each
//! module type; and `RewriteModuleTypes`, which gives each module type the form that its place
//! needs.
//!
//! The expected parameters come from an independent reachability model, and the other expected
//! values from the rules in the design of `#[cgp_module]` and in each function's doc, written
//! without running the code under test.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_module.md.

pub mod module_types;
