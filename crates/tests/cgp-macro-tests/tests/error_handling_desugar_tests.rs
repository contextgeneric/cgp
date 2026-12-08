//! Entrypoint for the tests of `desugar_error_handlers`, the visitor that `#[handle_error]` runs,
//! which rewrites the magic methods of a function body into calls of `CanRaiseError` and
//! `CanWrapError` and collects the bounds those calls need, and of `add_error_import`, which adds
//! the error import only when the item lacks one.
//!
//! The expected expressions come from the expansion table in the visitor's module doc, written
//! independently of the visitor, and are compared as token text; the spans have the location tests
//! of `cgp-tests`' `error_handling` target.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md.

pub mod error_handling_desugar;
