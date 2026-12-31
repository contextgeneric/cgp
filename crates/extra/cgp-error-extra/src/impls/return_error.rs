use cgp::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, HasErrorType,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

#[cgp_new_provider]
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
