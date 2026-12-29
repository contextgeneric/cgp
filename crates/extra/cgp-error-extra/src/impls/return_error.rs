use cgp::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, HasErrorType,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises a source error that is the context's error already, by returning it.
///
/// Under the component with a context, it hands the call to the raiser that the context wires
/// without one.
///
/// See [`ReturnError`](https://contextgeneric.dev/docs/reference/providers/error/return_error).
pub struct ReturnError;

#[cgp_provider]
impl<Context, E> ErrorRaiser<Context, E> for ReturnError
where
    Context: HasErrorType<Error = E>,
{
    fn raise_error(e: E) -> E {
        e
    }
}

delegate_components! {
    ReturnError {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}
