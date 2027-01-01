use core::fmt::Debug;

use cgp::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, HasErrorType,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises an error by a panic, with the source formatted by `Debug` as its message.
///
/// It suits a test or a prototype. A call never returns, so the context needs an error type that
/// it never sees.
///
/// Under the component with a context, it hands the call to the raiser that the context wires
/// without one.
///
/// See [`PanicOnError`](https://contextgeneric.dev/docs/reference/providers/error/panic_on_error).
pub struct PanicOnError;

#[cgp_provider]
impl<Context, E> ErrorRaiser<Context, E> for PanicOnError
where
    Context: HasErrorType,
    E: Debug,
{
    fn raise_error(e: E) -> Context::Error {
        panic!("{e:?}")
    }
}

delegate_components! {
    PanicOnError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}
