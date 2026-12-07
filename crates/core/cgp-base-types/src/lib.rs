#![doc = include_str!("../README.md")]
#![no_std]
#![warn(missing_docs)]

/// Re-exports the type-level primitives that the macros expand to.
/// Only the macros use this module; import from `cgp::prelude` or the defining module instead.
pub mod macro_prelude;
/// The type-level traits [`traits::StaticFormat`] and [`traits::ConcatPath`], and the kind traits
/// [`traits::ErrorImplKind`] and [`traits::DisplayImplKind`].
pub mod traits;
/// The type-level types [`types::Symbol`], [`types::Chars`], [`types::Cons`], [`types::Nil`], and
/// [`types::PathCons`]; the error messages [`types::ArgumentsWithContext`] and
/// [`types::FormattedArguments`]; and the kinds [`types::IsImplemented`] and
/// [`types::IsUnimplemented`].
pub mod types;
