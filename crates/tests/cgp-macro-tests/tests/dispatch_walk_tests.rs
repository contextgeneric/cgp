//! Entrypoint for the unit tests of the dispatch walk that `#[derive_dispatch]` and
//! `#[cgp_auto_dispatch]` share, in `cgp-macro-core`'s `types/dispatch/`: `classify_walk_lifetime`,
//! which picks each method's walk lifetime case; `DispatchSpec::for_component`, which reads a
//! component's traits into the specification the walk reads; `find_dispatched_type`, which finds
//! the dispatched type elsewhere in a signature; `dispatched_bounds`, which rewrites the trait's
//! bounds on the dispatched type parameter for a variant's payload; `undispatched_part`, which
//! gives every walk item the bounds that do not name it; `WalkNames`, which names the walk's
//! parameters; `validate_dispatch`, which rejects the trait shapes that no walk serves, in
//! each dispatch macro's wording; and, for a plain trait, `receiver_records`,
//! `DispatchSpec::for_plain_trait`, and `to_plain_trait_dispatch`, whose walks call each payload's
//! own impl from a blanket impl.
//!
//! The expected results come from each function's postcondition, as its doc comment states it,
//! and from the walk's lifetime rules in the knowledge base, and are written independently of
//! the code.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md.

pub mod dispatch_walk;
