//! Entrypoint for the tests of `#[derive_dyn]`'s checks: `check_dyn_component` and
//! `check_dyn_method`, which decide which consumer traits the dyn-compatible trait can carry before
//! anything is generated.
//!
//! The expected verdicts come from the checks' property, G6 of the dyn-provider design: a trait
//! passes exactly when every method has a `&self` receiver of any lifetime, no type or const
//! parameter, and no `impl Trait` in an argument or its return type at any depth, and the trait has
//! no associated const and no generic associated type. They are written independently of the code.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

pub mod dyn_desugar;
