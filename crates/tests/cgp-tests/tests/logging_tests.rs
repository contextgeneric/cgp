//! Entrypoint for the `logging` concept.
//!
//! Covers `cgp-log`'s components and `#[handle_log]`: `#[cgp_fn]` functions and `#[cgp_impl]`
//! providers log through a context's wiring, a level whose filter is wired to `IgnoreLog` skips its
//! calls before they evaluate their fields, a recorded call carries its site, message, and typed
//! fields after the context's common fields, and the attribute's expansion is pinned as a snapshot.
//! A call with a receiver logs through `CanLogWithContext` on its context, which `details` checks
//! with one call site run on two contexts. A context wires `CanFilterLog`, `CanLog`, and
//! `CanLogWithContext` per level or for every level at once, and a context that joins
//! `DefaultNamespace` wires them by their paths.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md and
//! cgp-knowledge-base/cgp/reference/components/can_log.md.

pub mod logging;
