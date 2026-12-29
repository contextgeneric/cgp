use cgp::error::{
    ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContextComponent, HasErrorType,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

#[cgp_new_provider]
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
