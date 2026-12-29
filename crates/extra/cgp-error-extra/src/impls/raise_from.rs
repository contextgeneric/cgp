use cgp::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, HasErrorType,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

/// Raises an error by converting its source with `From`.
///
/// The context's error type implements `From` for each source type that the provider serves.
///
/// Under the component with a context, it hands the call to the raiser that the context wires
/// without one.
///
/// See [`RaiseFrom`](https://contextgeneric.dev/docs/reference/providers/error/raise_from).
pub struct RaiseFrom;

#[cgp_provider]
impl<Context, E> ErrorRaiser<Context, E> for RaiseFrom
where
    Context: HasErrorType,
    Context::Error: From<E>,
{
    fn raise_error(e: E) -> Context::Error {
        e.into()
    }
}

delegate_components! {
    RaiseFrom {
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}
