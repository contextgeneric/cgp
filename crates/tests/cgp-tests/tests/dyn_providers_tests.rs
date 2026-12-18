//! Entrypoint for the `dyn_providers` concept.
//!
//! Covers `#[derive_dyn]`, which lets a context choose a component's provider at runtime: the
//! attribute adds a dyn-compatible trait, its impl for `AsDyn<Provider>`, and a `UseDyn<Tag>`
//! provider that reads a value of the dyn-compatible trait from the context's field `Tag` and calls
//! its methods. This concept owns the `#[derive_dyn]` expansion snapshot.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dyn.md and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

pub mod dyn_providers;
