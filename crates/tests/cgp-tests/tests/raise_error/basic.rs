use cgp::prelude::*;

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[raise_error(String)]
pub fn test_return_error() -> Result<(), Error> {
    Ok(())
}
