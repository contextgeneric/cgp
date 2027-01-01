//! Entrypoint for the `implicit_arguments` concept.
//!
//! Covers `#[implicit]` arguments: parameters removed from a `#[cgp_fn]` or
//! `#[cgp_impl]` signature and read from the context's fields through `HasField`
//! or a getter provider, with `CopyField` the default for owned values. An argument
//! with a source, `#[implicit(in foo)]`, reads from the argument `foo` instead. This
//! concept owns the `#[cgp_fn]` expansion snapshots (showing the generated field
//! and getter bounds and reads), and exercises implicit args in `#[cgp_impl]`
//! providers, including the implicit context parameter.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md,
//! cgp-knowledge-base/cgp/reference/macros/cgp_fn.md, and
//! cgp-knowledge-base/cgp/concepts/implicit-arguments.md.
#![allow(dead_code)]

pub mod implicit_arguments;
