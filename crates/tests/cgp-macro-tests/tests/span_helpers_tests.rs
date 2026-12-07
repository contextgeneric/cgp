//! Entrypoint for the tests of `cgp-macro-core`'s span helpers, which re-span generated tokens so
//! that error carets and `#[track_caller]` locations point at what the user wrote.
//!
//! Outside a procedural macro, `proc-macro2` runs in its fallback mode, where every span is the
//! same and carries no source text, so these tests check the helpers' token text and traversal
//! rather than the spans they set. The spans can be checked only end to end, by the location tests
//! of a macro that uses the helpers.
//!
//! See cgp-knowledge-base/cgp/implementation/README.md#spans.

pub mod span_helpers;
