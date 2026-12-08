use core::error::Error;
use core::fmt::Display;

use crate::types::{ArgumentsWithContext, FormattedArguments, IsImplemented, IsUnimplemented};

/// Whether a type implements `core::error::Error`, so that one error raiser can serve standard
/// errors and other source types through separate impls of a trait keyed on the kind.
///
/// Every `Error` type has the kind [`IsImplemented`], through the blanket impl. The crate that owns
/// a type that does not implement `Error` may give it the kind [`IsUnimplemented`]; only that
/// crate can, and its own build then fails if the type ever implements `Error`.
///
/// Property: for all T: Error, `<T as ErrorImplKind>::Kind == IsImplemented`.
pub trait ErrorImplKind {
    /// [`IsImplemented`] or [`IsUnimplemented`].
    type Kind;
}

impl<T: Error> ErrorImplKind for T {
    type Kind = IsImplemented;
}

impl<Context: ?Sized> ErrorImplKind for ArgumentsWithContext<'_, Context> {
    type Kind = IsUnimplemented;
}

impl ErrorImplKind for FormattedArguments<'_> {
    type Kind = IsUnimplemented;
}

/// Whether a type implements `Display`, so that one error wrapper can serve displayable details
/// and other detail types through separate impls of a trait keyed on the kind.
///
/// Every `Display` type has the kind [`IsImplemented`], through the blanket impl. The crate that
/// owns a type that does not implement `Display` may give it the kind [`IsUnimplemented`]; only
/// that crate can, and its own build then fails if the type ever implements `Display`.
///
/// Property: for all T: Display, `<T as DisplayImplKind>::Kind == IsImplemented`.
pub trait DisplayImplKind {
    /// [`IsImplemented`] or [`IsUnimplemented`].
    type Kind;
}

impl<T: Display> DisplayImplKind for T {
    type Kind = IsImplemented;
}

impl<Context: ?Sized> DisplayImplKind for ArgumentsWithContext<'_, Context> {
    type Kind = IsUnimplemented;
}

impl DisplayImplKind for FormattedArguments<'_> {
    type Kind = IsUnimplemented;
}
