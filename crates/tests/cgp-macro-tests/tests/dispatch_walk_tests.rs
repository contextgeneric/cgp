//! Entrypoint for the unit tests of the dispatch walk that `#[derive_dispatch]` generates, in
//! `cgp-macro-core`'s `types/dispatch/`: `classify_walk_lifetime`, which picks each method's
//! walk lifetime case, and `DispatchSpec::for_component`, which reads a component's traits into
//! the specification the walk reads.
//!
//! The expected results come from each function's postcondition, as its doc comment states it,
//! and from the walk's lifetime rules in the knowledge base, and are written independently of
//! the code.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

pub mod dispatch_walk;
