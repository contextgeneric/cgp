//! Entrypoint for the `builder_functions` concept.
//!
//! Covers builder steps: `#[builder(field => method)]` and `#[builder(.. => method)]` on a
//! `#[cgp_fn]` generate a trait whose method consumes a partial record, runs the source function
//! on it, and inserts the result with `BuildField` or `CanBuildFrom`. A source without a receiver
//! generates an initializer, which starts the build from `HasBuilder::builder()`. `#[builder]` on
//! a `pub` function of a `#[cgp_module]` generates a step over the module trait. `#[cgp_builder]`
//! chains steps into a composite, with `#[use_builder]` chains, `#[finalize]`, and branches. The
//! tests run each kind of step, each function form, each composite, and a step whose provider reads
//! a built field. Each test checks the values that its source functions specify. This concept owns
//! the step and composite expansion snapshots.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.
#![allow(dead_code)]

pub mod builder_functions;
