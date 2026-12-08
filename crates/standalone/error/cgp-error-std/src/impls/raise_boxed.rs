use alloc::boxed::Box;
use alloc::string::{String, ToString};
use core::error::Error as StdError;
use core::fmt::Display;

use cgp::base::traits::{DisplayImplKind, ErrorImplKind};
use cgp::base::types::{IsImplemented, IsUnimplemented};
use cgp::error::{ErrorRaiser, ErrorRaiserComponent, ErrorWrapper, ErrorWrapperComponent};
use cgp::prelude::*;

use crate::{Error, StringError, WrapError};

/// Boxes a standard error without formatting it, so the source stays available to `downcast_ref`
/// and to the error chain, and wraps a `Display` detail in a [`WrapError`].
///
/// It also raises a message of `#[handle_error]`, an [`ArgumentsWithContext`] or a
/// [`FormattedArguments`], as a [`StringError`] holding its text, and wraps with its text in a
/// [`WrapError`]. The raiser picks the conversion through [`ErrorImplKind`] and the wrapper
/// through [`DisplayImplKind`], so one wiring line serves both kinds of source.
pub struct RaiseBoxedStdError;

/// Converts a source error of the kind `Kind` into a boxed standard [`Error`], for
/// [`RaiseBoxedStdError`].
///
/// A standard error is boxed, keeping its value, and a formatted message becomes a [`StringError`]
/// holding its text.
pub trait IntoBoxedError<Kind> {
    /// Converts the source error.
    #[track_caller]
    fn into_boxed_error(self) -> Error;
}

impl<E> IntoBoxedError<IsImplemented> for E
where
    E: StdError + Send + Sync + 'static,
{
    fn into_boxed_error(self) -> Error {
        Box::new(self)
    }
}

impl<Context: ?Sized> IntoBoxedError<IsUnimplemented> for ArgumentsWithContext<'_, Context> {
    fn into_boxed_error(self) -> Error {
        Box::new(StringError::from(self.arguments.to_string()))
    }
}

impl IntoBoxedError<IsUnimplemented> for FormattedArguments<'_> {
    fn into_boxed_error(self) -> Error {
        Box::new(StringError::from(self.arguments.to_string()))
    }
}

/// Formats a detail of the kind `Kind` as the message of a [`WrapError`], for
/// [`RaiseBoxedStdError`].
///
/// A displayable detail gives its `Display` text, and a formatted message its own text.
pub trait IntoBoxedContext<Kind> {
    /// The detail's message.
    #[track_caller]
    fn into_boxed_context(self) -> String;
}

impl<Detail> IntoBoxedContext<IsImplemented> for Detail
where
    Detail: Display,
{
    fn into_boxed_context(self) -> String {
        self.to_string()
    }
}

impl<Context: ?Sized> IntoBoxedContext<IsUnimplemented> for ArgumentsWithContext<'_, Context> {
    fn into_boxed_context(self) -> String {
        self.arguments.to_string()
    }
}

impl IntoBoxedContext<IsUnimplemented> for FormattedArguments<'_> {
    fn into_boxed_context(self) -> String {
        self.arguments.to_string()
    }
}

#[cgp_impl(RaiseBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<E> ErrorRaiser<E>
where
    E: ErrorImplKind + IntoBoxedError<E::Kind>,
{
    fn raise_error(e: E) -> Error {
        e.into_boxed_error()
    }
}

#[cgp_impl(RaiseBoxedStdError)]
#[use_type(HasErrorType.{Error = crate::Error})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: DisplayImplKind + IntoBoxedContext<Detail::Kind>,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        Box::new(WrapError {
            detail: detail.into_boxed_context(),
            source: error,
        })
    }
}
