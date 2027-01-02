//! Entrypoint for the `dyn_dispatch` concept.
//!
//! Covers `#[derive_dyn_dispatch]`, which lets a component take a trait object in the argument that
//! each method marks with `#[dispatch]`: the attribute adds a dyn-compatible trait, which every
//! value that a context can pass to the component implements, and a `UseDynDispatch` provider that
//! calls the provider wired for the type behind a pointer. This concept owns the
//! `#[derive_dyn_dispatch]` expansion snapshot.
//!
//! The promise that the files check part by part: for all contexts `c`, values `v: V` that `c`
//! accepts, and pointers `p` to `v` as a trait object, each method called with `&p` gives the
//! result and the effects of the same method with `&v`. It relies on `Deref` and `DerefMut` giving
//! access to the value behind a pointer, and on Rust calling the impl of the type behind a trait
//! object.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dyn_dispatch.md and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn_dispatch.md.

pub mod dyn_dispatch;
