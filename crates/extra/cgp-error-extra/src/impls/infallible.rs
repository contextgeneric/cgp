use core::convert::Infallible;

use cgp::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, HasErrorType,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises an `Infallible` error, which has no value, so the call never happens.
///
/// It serves generic code over an operation that cannot fail, whose error is `Infallible`.
///
/// Under the component with a context, it hands the call to the raiser that the context wires
/// without one.
///
/// See
/// [`RaiseInfallible`](https://contextgeneric.dev/docs/reference/providers/error/raise_infallible).
pub struct RaiseInfallible;

#[cgp_provider]
impl<Context> ErrorRaiser<Context, Infallible> for RaiseInfallible
where
    Context: HasErrorType,
{
    fn raise_error(e: Infallible) -> Context::Error {
        match e {}
    }
}

delegate_components! {
    RaiseInfallible {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}
