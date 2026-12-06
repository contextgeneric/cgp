use alloc::format;

use anyhow::anyhow;
use cgp::error::{ErrorRaiser, ErrorRaiserComponent, ErrorWrapper, ErrorWrapperComponent};
use cgp::macro_prelude::ArgumentsWithContext;
use cgp::prelude::*;

/// TODO: docs
pub struct AnyhowArguments;

#[cgp_impl(AnyhowArguments)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<'a, Context> ErrorRaiser<ArgumentsWithContext<'a, Context>> {
    fn raise_error(source_error: ArgumentsWithContext<'a, Context>) -> anyhow::Error {
        anyhow!("{}", source_error.arguments)
    }
}

#[cgp_impl(AnyhowArguments)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<'a, Context> ErrorWrapper<ArgumentsWithContext<'a, Context>> {
    fn wrap_error(error: Error, detail: ArgumentsWithContext<'a, Context>) -> Error {
        error.context(format!("{}", detail.arguments))
    }
}
