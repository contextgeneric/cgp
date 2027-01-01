//! Entrypoint for the tests of the snapshot macros' view, written `only: [...]` after a snapshot's
//! binding: `select_items`, which keeps the items an expansion's view selects by name prefix, and
//! the parsing of the view.
//!
//! The expected items come from `select_items`'s postcondition, as its doc comment states it, and
//! are written independently of the code.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/snapshot_macros.md.

pub mod snapshot_views;
