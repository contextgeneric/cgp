use cgp::error::{
    ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContextComponent, HasErrorType,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

/// Wraps an error by returning it as it is and dropping the detail.
///
/// It serves a context whose error type has no place for details.
///
/// Under the component with a context, it hands the call to the wrapper that the context wires
/// without one.
///
/// See [`DiscardDetail`](https://contextgeneric.dev/docs/reference/providers/error/discard_detail).
pub struct DiscardDetail;

#[cgp_provider]
impl<Context, Detail> ErrorWrapper<Context, Detail> for DiscardDetail
where
    Context: HasErrorType,
{
    fn wrap_error(error: Context::Error, _detail: Detail) -> Context::Error {
        error
    }
}

delegate_components! {
    DiscardDetail {
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
