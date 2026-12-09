//! Entrypoint for the `logging` concept.
//!
//! Covers `cgp-log`'s components without `#[handle_log]`: a context wires `CanFilterLog` and
//! `CanLog` per level or for every level at once, a level whose filter is wired to `IgnoreLog`
//! skips its calls before they evaluate their fields, and both log details reach the provider a
//! level is wired to through the bounds a log call writes. The tests write each call by hand in
//! the shape a log call takes, through providers each test defines.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md.

pub mod logging;
