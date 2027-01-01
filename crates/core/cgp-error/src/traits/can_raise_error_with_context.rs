use cgp::component::{DefaultNamespace, UseDelegate};
use cgp_macro::cgp_component;

use crate::traits::has_error_type::HasErrorType;

/// The component that converts a concrete source error into the context's abstract error type, for
/// a call made with a receiver, giving the provider the context to read from.
///
/// `#[handle_error]` raises through it in a function with a receiver, and through
/// [`CanRaiseError`](crate::CanRaiseError) in one without. A context whose raisers do not read the
/// context can name one raiser of `cgp::extra::error` for both components, since each hands a call
/// with a receiver to the context's plain raiser.
/// [`RaiseErrorWithoutContext`](crate::RaiseErrorWithoutContext) does the same beside raisers of
/// the program's own. In `DefaultNamespace`, both components stand at `@cgp.core.error.raiser`.
///
/// See
/// [`CanRaiseErrorWithContext`](https://contextgeneric.dev/docs/reference/components/can_raise_error_with_context).
#[cgp_component(ErrorRaiserWithContext)]
#[prefix(@cgp.core.error.raiser in DefaultNamespace)]
#[derive_delegate(UseDelegate<SourceError>)]
#[use_type(HasErrorType.Error)]
pub trait CanRaiseErrorWithContext<SourceError> {
    /// `#[track_caller]` here applies to every provider impl and to the generated forwarding
    /// impls, so an error library that records `Location::caller()` sees the caller's line.
    #[track_caller]
    fn raise_error_with_context(&self, error: SourceError) -> Error;
}
