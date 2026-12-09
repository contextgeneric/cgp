//! Entrypoint for the tests of `#[handle_log]`'s lowering: `LogMacroArgs::parse`, the parser of the
//! magic macros' arguments.
//!
//! The expected values come from the magic macros' grammar in the knowledge base's reference
//! document, written independently of the parser, and are compared as token text.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_log.md.

pub mod log_handling_desugar;
