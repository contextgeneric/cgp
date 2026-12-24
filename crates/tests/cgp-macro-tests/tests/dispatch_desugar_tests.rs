//! Entrypoint for the tests of `#[derive_dispatch]`'s preprocessing step: `extract_dispatch`,
//! which removes and records each `#[dispatch]` marker, and the walks and `UseDispatch` impl that
//! the component's expansion generates.
//!
//! The expected records and items come from each function's postcondition, as its doc comment
//! states it, and are written independently of the code. The rejected shapes are in
//! `parser_rejections`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

pub mod dispatch_desugar;
