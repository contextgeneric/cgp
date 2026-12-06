use cgp::prelude::*;

#[cgp_fn]
#[raise_error(String)]
pub fn test_return_error() -> Result<(), Error> {
    Ok(())
}
