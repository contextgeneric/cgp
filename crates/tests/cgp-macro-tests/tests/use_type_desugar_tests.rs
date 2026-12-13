//! Entrypoint for the tests of `#[use_type]`'s lowering of its `open` imports: the contextual
//! `open` keyword in `UseTypeIdent`, the pin each open import adds to the impl's `where` clause,
//! and `OpenModuleTypes`, the visitor that rewrites a consumer's struct expressions, patterns, and
//! variant paths to reach the module's alias with its arguments.
//!
//! The expected tokens come from the rewrite table in `OpenModuleTypes`' doc and from the design of
//! the pin, written independently of the code, and are compared as token text.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

pub mod use_type_desugar;
