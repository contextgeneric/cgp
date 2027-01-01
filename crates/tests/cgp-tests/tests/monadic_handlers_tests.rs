//! Entrypoint for the `monadic_handlers` concept.
//!
//! Covers CGP's monadic handler combinators: composing `Computer` handlers
//! through a monad with `PipeMonadic`, and the `OrElse`/`AndThen` binders that
//! sequence a handler within the `or_else` and `and_then` monads. These are
//! runtime tests: a passing test checks the computed value, not only that the
//! code compiles.
//!
//! See cgp-knowledge-base/cgp/concepts/monadic-handlers.md and
//! cgp-knowledge-base/cgp/reference/providers/monad_providers.md.
#![allow(dead_code)]

pub mod monadic_handlers;
