//! Entrypoint for the tests of the parts of `#[derive_dyn_dispatch]` that decide something, in
//! `cgp-macro-core`: `DynDispatchSpec::parse`, which reads the marked argument of each method;
//! `to_dyn_dispatch_signature`, which turns that argument into the receiver of a dyn method; and
//! `erase_dispatched_param` with `without_relaxed_bounds`, which divide a trait's bounds between
//! the dyn-compatible trait and the impls.
//!
//! The expected results come from each function's postcondition, as its doc comment states it.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn_dispatch.md.

pub mod dyn_dispatch_desugar;
