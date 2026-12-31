//! This crate holds the shared core of CGP's procedural macros: the AST types, parsers, visitors,
//! and code-generation helpers the macro crates build on.
//!
//! See [`#[cgp_component]`](https://contextgeneric.dev/docs/reference/macros/cgp_component) and [`#[cgp_impl]`](https://contextgeneric.dev/docs/reference/macros/cgp_impl) for the macros it builds.
#![warn(missing_docs)]

// The place after a token comes from the compiler alone, and `proc-macro2` does not give it.
extern crate proc_macro;

/// The markers of the `cgp` items that the macros write, each printing the item's path.
pub mod exports;
/// The shared parsing and code-generation helpers.
pub mod functions;
/// The helper macros the AST types use.
pub mod macros;
/// The names that the macros derive from the names in their input.
pub mod names;
/// The shared traits the AST types implement.
pub mod traits;
/// The AST types for the macros.
pub mod types;
/// The items of `quote` and `proc-macro2` that the exported helper macros name, so that a crate
/// which calls such a macro needs neither for it.
pub mod vendor;
/// The visitors that rewrite the parsed items.
pub mod visitors;
