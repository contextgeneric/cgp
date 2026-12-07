use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn foo(&self, #[implicit] foo: &str) -> Result<(), Error> {
    Err(raise_error!("foo: {foo}"))
}

#[cgp_fn]
#[uses(Foo)]
#[handle_error]
pub fn bar(&self, #[implicit] bar: &str) -> Result<(), Error> {
    self.foo().wrap_error("bar: {bar}")
}

fn string_error() -> Result<(), String> {
    Err("string error".to_owned())
}

#[cgp_fn]
#[handle_error]
pub fn baz(&self, #[implicit] baz: &str) -> Result<(), Error> {
    string_error().raise_and_wrap_error::<String>("baz: {baz}")
}
