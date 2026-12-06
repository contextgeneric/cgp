use anyhow::anyhow;
use cgp::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::macro_prelude::ArgumentsWithContext;
use cgp::prelude::*;

/// TODO: docs
pub struct AnyhowArgumentsWithContext;

#[cgp_impl(AnyhowArgumentsWithContext)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<'a, Context> ErrorRaiser<ArgumentsWithContext<'a, Context>> {
    fn raise_error(source_error: ArgumentsWithContext<'a, Context>) -> anyhow::Error {
        anyhow!("{}", source_error.arguments)
    }
}
