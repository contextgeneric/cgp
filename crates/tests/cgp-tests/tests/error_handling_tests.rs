//! Entrypoint for the `error_handling` concept.
//!
//! Covers `#[handle_error]`, which lets a `#[cgp_fn]` function or a `#[cgp_impl]` provider raise
//! and wrap errors through magic methods: `raise_error!`, `.raise_error()`, `.wrap_error()`, and
//! `.raise_and_wrap_error()`. The tests run each magic method end to end against test-local error
//! providers, check where each error records its location, when a message's arguments run, and what
//! the rewrite keeps as written. One test wires a raiser that adds a detail from the context to
//! each message before `DisplayError` raises it. Two more tests check how `DisplayError` formats
//! messages and other displayable values for a context whose error is a `String`. Another pair
//! checks that `RaiseErrorWithoutContext` and `WrapErrorWithoutContext` forward to the plain
//! components. The last tests check that each general raiser and wrapper serves the components with
//! a context through these two, and that one entry at a path of `DefaultNamespace` wires both ways
//! to raise or to wrap.
//! This concept owns the `#[handle_error]` expansion snapshots, one per host.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md.

pub mod error_handling;
