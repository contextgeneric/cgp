//! Entrypoint for the tests of `#[handle_error]`'s lowering: `desugar_error_handlers`, the visitor
//! that rewrites the magic methods of a function body into calls of `CanRaiseError` and
//! `CanWrapError` and collects the bounds those calls need; `HandleErrorAttribute::desugar_body`,
//! which joins those bounds with the attribute's listed source errors;
//! `HandleErrorAttribute::desugar_impl_items`, which joins the bounds of a provider's methods;
//! `add_error_import`, which
//! adds the error import only when the item lacks one; and `ItemCgpImpl::qualified_self`, which
//! reads the context type from a `#[cgp_impl]` header.
//!
//! The expected expressions come from the expansion table in the visitor's module doc, written
//! independently of the visitor, and are compared as token text; the spans have the location tests
//! of `cgp-tests`' `error_handling` target.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md.

pub mod error_handling_desugar;
