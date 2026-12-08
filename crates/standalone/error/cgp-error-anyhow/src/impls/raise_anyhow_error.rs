use alloc::string::{String, ToString};
use core::error::Error as StdError;
use core::fmt::Display;

use anyhow::anyhow;
use cgp::base::traits::{DisplayImplKind, ErrorImplKind};
use cgp::base::types::{IsImplemented, IsUnimplemented};
use cgp::error::{ErrorRaiser, ErrorRaiserComponent, ErrorWrapper, ErrorWrapperComponent};
use cgp::prelude::*;

/// Raises a standard error into [`anyhow::Error`] without formatting it, so the source stays
/// available to `downcast_ref` and to the error chain, and wraps a detail as anyhow context.
///
/// It also raises a message of `#[handle_error]`, an [`ArgumentsWithContext`] or a
/// [`FormattedArguments`], as a new error holding its text, and wraps with its text. The raiser
/// picks the conversion through [`ErrorImplKind`] and the wrapper through [`DisplayImplKind`], so
/// one wiring line serves both kinds of source.
pub struct RaiseAnyhowError;

/// Converts a source error of the kind `Kind` into an [`anyhow::Error`], for
/// [`RaiseAnyhowError`].
///
/// A standard error converts with `Into`, keeping its value, and a formatted message becomes a new
/// error holding its text.
pub trait IntoAnyhowError<Kind> {
    /// Converts the source error, passing the caller's location on to anyhow.
    #[track_caller]
    fn into_anyhow_error(self) -> anyhow::Error;
}

impl<E> IntoAnyhowError<IsImplemented> for E
where
    E: StdError + Send + Sync + 'static,
{
    fn into_anyhow_error(self) -> anyhow::Error {
        self.into()
    }
}

impl<Context: ?Sized> IntoAnyhowError<IsUnimplemented> for ArgumentsWithContext<'_, Context> {
    fn into_anyhow_error(self) -> anyhow::Error {
        anyhow!("{}", self.arguments)
    }
}

impl IntoAnyhowError<IsUnimplemented> for FormattedArguments<'_> {
    fn into_anyhow_error(self) -> anyhow::Error {
        anyhow!("{}", self.arguments)
    }
}

/// Adds a detail of the kind `Kind` to an [`anyhow::Error`] as context, for
/// [`RaiseAnyhowError`].
///
/// A displayable detail becomes the context, and a formatted message adds its text as the context.
pub trait IntoAnyhowContext<Kind> {
    /// Adds the detail to `error`, passing the caller's location on to anyhow.
    #[track_caller]
    fn into_anyhow_context(self, error: anyhow::Error) -> anyhow::Error;
}

impl<Detail> IntoAnyhowContext<IsImplemented> for Detail
where
    Detail: Display + Send + Sync + 'static,
{
    fn into_anyhow_context(self, error: anyhow::Error) -> anyhow::Error {
        error.context(self)
    }
}

impl<Context: ?Sized> IntoAnyhowContext<IsUnimplemented> for ArgumentsWithContext<'_, Context> {
    fn into_anyhow_context(self, error: anyhow::Error) -> anyhow::Error {
        error.context::<String>(self.arguments.to_string())
    }
}

impl IntoAnyhowContext<IsUnimplemented> for FormattedArguments<'_> {
    fn into_anyhow_context(self, error: anyhow::Error) -> anyhow::Error {
        error.context::<String>(self.arguments.to_string())
    }
}

#[cgp_impl(RaiseAnyhowError)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<E> ErrorRaiser<E>
where
    E: ErrorImplKind + IntoAnyhowError<E::Kind>,
{
    fn raise_error(e: E) -> Error {
        e.into_anyhow_error()
    }
}

#[cgp_impl(RaiseAnyhowError)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: DisplayImplKind + IntoAnyhowContext<Detail::Kind>,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        detail.into_anyhow_context(error)
    }
}
