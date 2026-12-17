//! Entrypoint for the `dispatch_derive` concept.
//!
//! Covers `#[derive_dispatch]`, which lets a component dispatch the value that each method marks
//! with `#[dispatch]` on its enum variant: the attribute adds one hidden walk per method over the
//! enum's variant list and a `UseDispatch<Inner>` provider that calls `Inner` with the matched
//! variant's payload. This concept owns the `#[derive_dispatch]` expansion snapshots.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

pub mod dispatch_derive;
