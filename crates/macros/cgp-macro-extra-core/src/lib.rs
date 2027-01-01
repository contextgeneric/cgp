//! This crate holds the shared core of CGP's extra procedural macros: their AST types, parsers, and
//! visitors.
//!
//! See [`#[cgp_computer]`](https://contextgeneric.dev/docs/reference/macros/cgp_computer) and [`#[cgp_producer]`](https://contextgeneric.dev/docs/reference/macros/cgp_producer) for the macros it builds.
#![warn(missing_docs)]

/// The markers of the `cgp` items that the extra macros write, each printing the item's path.
pub mod exports;
/// The shared parsing and code-generation helpers.
pub mod functions;
/// The AST types for the extra macros.
pub mod types;
/// The visitor that searches a type for an `impl Trait`.
pub mod visitors;
