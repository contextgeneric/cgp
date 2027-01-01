//! Entrypoint for the `cgp_modules` concept.
//!
//! Covers `#[cgp_module]`, which turns an inline module into one blanket trait whose associated
//! types are the module's public types and whose methods are its public functions, with a private
//! trait for its private functions, an inner module of types over the abstract types, an alias per
//! module type over the context and every module generic, lifetimes and consts included, `Self` in
//! a module type as the context, and a glob re-export; and the consumers that open its types with
//! `#[use_type]`'s open import. The module's functions also call themselves and each other, over a
//! recursive module type too, and an `async fn` does so through `Box::pin`. This concept OWNS the
//! canonical `#[cgp_module]` expansion snapshots.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.
#![allow(dead_code)]

pub mod cgp_modules;
