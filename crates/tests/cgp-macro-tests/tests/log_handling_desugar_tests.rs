//! Entrypoint for the tests of `#[handle_log]`'s lowering: `LogMacroArgs::parse`, the parser of the
//! magic macros' arguments; `desugar_log_handlers`, the visitor that rewrites each magic macro into
//! a `CanFilterLog` check and a call of `CanLogWithContext` or `CanLog`, by the receiver, and
//! collects the bounds they need; and the hosts' order of the `#[handle_log]` and `#[handle_error]`
//! passes.
//!
//! The expected values come from the magic macros' grammar and the expansion table in the visitor's
//! module doc, written independently of the parser and the visitor, and are compared as token text.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

pub mod log_handling_desugar;
