use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn raise_message(&self, #[implicit] message: &str) -> Result<(), Error> {
    Err(raise_error!("message: {message}"))
}

#[cgp_fn]
#[uses(RaiseMessage)]
#[handle_error]
pub fn wrap_message(&self, #[implicit] detail: &str) -> Result<(), Error> {
    self.raise_message().wrap_error("detail: {detail}")
}

fn string_error() -> Result<(), String> {
    Err("string error".to_owned())
}

#[cgp_fn]
#[handle_error]
pub fn raise_and_wrap_string(&self, #[implicit] detail: &str) -> Result<(), Error> {
    string_error().raise_and_wrap_error::<String>("detail: {detail}")
}
