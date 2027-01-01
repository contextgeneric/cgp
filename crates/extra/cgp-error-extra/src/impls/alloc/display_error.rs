use alloc::string::{String, ToString};
use core::fmt::Display;

use cgp::base::traits::DisplayImplKind;
use cgp::base::types::{IsImplemented, IsUnimplemented};
use cgp::error::{
    CanRaiseError, CanWrapError, ErrorRaiser, ErrorRaiserComponent,
    ErrorRaiserWithContextComponent, ErrorWrapper, ErrorWrapperComponent,
    ErrorWrapperWithContextComponent, RaiseErrorWithoutContext, WrapErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises an error by formatting its source with `Display`.
///
/// It also formats a message of `#[handle_error]`, a [`FormattedArguments`], into its text, picking
/// the conversion through [`DisplayImplKind`].
///
/// Under the components with a context, it hands the call to the raiser or wrapper that the context
/// wires without one.
///
/// See [`DisplayError`](https://contextgeneric.dev/docs/reference/providers/error/display_error).
pub struct DisplayError;

/// Formats a value of the kind `Kind` as a `String`, for [`DisplayError`].
///
/// A displayable value gives its `Display` text, and a formatted message its own text.
///
/// See [`DisplayError`](https://contextgeneric.dev/docs/reference/providers/error/display_error).
pub trait IntoDisplayString<Kind> {
    /// The value's text.
    fn into_display_string(self) -> String;
}

impl<T> IntoDisplayString<IsImplemented> for T
where
    T: Display,
{
    fn into_display_string(self) -> String {
        self.to_string()
    }
}

impl IntoDisplayString<IsUnimplemented> for FormattedArguments<'_> {
    fn into_display_string(self) -> String {
        self.arguments.to_string()
    }
}

#[cgp_provider]
impl<Context, E> ErrorRaiser<Context, E> for DisplayError
where
    Context: CanRaiseError<String>,
    E: DisplayImplKind + IntoDisplayString<E::Kind>,
{
    fn raise_error(e: E) -> Context::Error {
        Context::raise_error(e.into_display_string())
    }
}

#[cgp_provider]
impl<Context, Detail> ErrorWrapper<Context, Detail> for DisplayError
where
    Context: CanWrapError<String>,
    Detail: DisplayImplKind + IntoDisplayString<Detail::Kind>,
{
    fn wrap_error(error: Context::Error, detail: Detail) -> Context::Error {
        Context::wrap_error(error, detail.into_display_string())
    }
}

delegate_components! {
    DisplayError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
