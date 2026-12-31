#![no_std]
//! This crate provides CGP's monadic handlers, which compose handlers through a monad.
//!
//! See [`MonadicBind`](https://contextgeneric.dev/docs/reference/traits/monad/monadic_bind), [`MonadLayer`](https://contextgeneric.dev/docs/reference/traits/monad/monad_layer), and [`PipeMonadic`](https://contextgeneric.dev/docs/reference/providers/monad/pipe_monadic).
#![warn(missing_docs)]

/// The monads: identity, `and_then`, and `or_else`.
pub mod monadic;
/// The monadic providers, such as [`providers::PipeMonadic`].
pub mod providers;
/// The monad traits: the bind step, the layer over an output, and the stacking of two monads.
pub mod traits;
