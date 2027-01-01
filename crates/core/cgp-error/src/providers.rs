use cgp_macro::cgp_impl;

use crate::{
    CanRaiseError, CanWrapError, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorWrapperWithContext, ErrorWrapperWithContextComponent, HasErrorType,
};

/// Serves a raise made with a receiver through the context's own `CanRaiseError`, discarding the
/// context, for a context whose raisers do not read it.
///
/// See
/// [`RaiseErrorWithoutContext`](https://contextgeneric.dev/docs/reference/providers/error/raise_error_without_context).
pub struct RaiseErrorWithoutContext;

#[cgp_impl(RaiseErrorWithoutContext)]
#[uses(CanRaiseError<SourceError>)]
#[use_type(HasErrorType.Error)]
impl<SourceError> ErrorRaiserWithContext<SourceError> {
    fn raise_error_with_context(&self, error: SourceError) -> Error {
        Self::raise_error(error)
    }
}

/// Serves a wrap made with a receiver through the context's own `CanWrapError`, discarding the
/// context, for a context whose wrappers do not read it.
///
/// See
/// [`WrapErrorWithoutContext`](https://contextgeneric.dev/docs/reference/providers/error/wrap_error_without_context).
pub struct WrapErrorWithoutContext;

#[cgp_impl(WrapErrorWithoutContext)]
#[uses(CanWrapError<Detail>)]
#[use_type(HasErrorType.Error)]
impl<Detail> ErrorWrapperWithContext<Detail> {
    fn wrap_error_with_context(&self, error: Error, detail: Detail) -> Error {
        Self::wrap_error(error, detail)
    }
}
