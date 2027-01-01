use cgp::component::{DefaultNamespace, UseDelegate};
use cgp_macro::cgp_component;

use crate::traits::HasErrorType;

/// The component that folds a piece of detail into an error the context already holds, for a call
/// made with a receiver, giving the provider the context to read from.
///
/// `#[handle_error]` wraps through it in a function with a receiver, and through
/// [`CanWrapError`](crate::CanWrapError) in one without. A context whose wrappers do not read the
/// context can name one wrapper of `cgp::extra::error` for both components, since each hands a call
/// with a receiver to the context's plain wrapper.
/// [`WrapErrorWithoutContext`](crate::WrapErrorWithoutContext) does the same beside wrappers of
/// the program's own. In `DefaultNamespace`, both components stand at `@cgp.core.error.wrapper`.
///
/// See
/// [`CanWrapErrorWithContext`](https://contextgeneric.dev/docs/reference/components/can_wrap_error_with_context).
#[cgp_component(ErrorWrapperWithContext)]
#[prefix(@cgp.core.error.wrapper in DefaultNamespace)]
#[derive_delegate(UseDelegate<Detail>)]
#[use_type(HasErrorType.Error)]
pub trait CanWrapErrorWithContext<Detail> {
    /// `#[track_caller]` here applies to every provider impl and to the generated forwarding
    /// impls, so an error library that records `Location::caller()` sees the caller's line.
    #[track_caller]
    fn wrap_error_with_context(&self, error: Error, detail: Detail) -> Error;
}
