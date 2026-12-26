//! Entrypoint for the unit tests of the decisions that place an `#[implicit]` argument's bound and
//! read, in `cgp-macro-core`'s `types/implicits/`: `find_source`, which finds the argument that
//! `in foo` names; `owner_of`, which finds the type that has the field and how the read borrows
//! the source; `check_context_reads`, which says whether a function's reads from the context are
//! allowed together; and `group_by_owner`, which joins the bounds into the predicates of the
//! `where` clause.
//!
//! The expected results come from each function's postcondition, as its doc comment states it.

pub mod implicit_source;
