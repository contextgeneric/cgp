//! Entrypoint for the unit tests of the decisions that place an `#[implicit]` argument's bound and
//! read, in `cgp-macro-core`'s `types/implicits/`: `group_by_owner`, which joins the bounds into
//! the predicates of the `where` clause.
//!
//! The expected results come from each function's postcondition, as its doc comment states it.

pub mod implicit_source;
