//! Entrypoint for the unit tests of `#[cgp_module]`'s module types: `collect_type_mentions`, which
//! reads the abstract-type aliases, `#[generics]` parameters, and module types a module type's body
//! names, and `infer_module_type_params`, which gives each module type its parameters by a fixed
//! point over those mentions.
//!
//! The expected parameters come from an independent reachability model, and the expected mentions
//! from the rule in `collect_type_mentions`' doc, written without running the code under test.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/cgp_module.md.

pub mod module_types;
