//! Entrypoint for the `builder_functions` concept.
//!
//! Covers builder steps: `#[builder(field => method)]` and `#[builder(.. => method)]` on a
//! `#[cgp_fn]` generate a trait whose method consumes a partial record, runs the source function
//! on it, and inserts the result with `BuildField` or `CanBuildFrom`. A source without a receiver
//! generates an initializer, which starts the build from `HasBuilder::builder()`. The tests run
//! each kind of step and each function form against the values their source functions specify.
//! This concept owns the step expansion snapshots.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.
#![allow(dead_code)]

pub mod builder_functions;
