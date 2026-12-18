//! Entrypoint for the tests of `#[derive_dispatch]`'s preprocessing step: `extract_dispatch`,
//! which removes and records each `#[dispatch]` marker, `find_dispatched_type`, which finds the
//! dispatched type elsewhere in a signature, and `dispatched_bounds`, which rewrites the trait's
//! bounds on the dispatched type parameter for a variant's payload.
//!
//! The expected records, uses, and bounds come from each function's postcondition, as its doc
//! comment states it, and are written independently of the code. The rejected shapes are in
//! `parser_rejections`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

pub mod dispatch_desugar;
