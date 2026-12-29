#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

/// The monads: identity, `and_then`, and `or_else`.
pub mod monadic;
/// The monadic providers, such as [`providers::PipeMonadic`].
pub mod providers;
/// The monad traits: the bind step, the layer over an output, and the stacking of two monads.
pub mod traits;
