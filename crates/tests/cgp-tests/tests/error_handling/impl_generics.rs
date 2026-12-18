//! A `#[cgp_fn]` that carries both `#[handle_error]` and `#[impl_generics(...)]` generates an impl
//! with the message bound and the impl-only parameter, and its message formats an implicit argument
//! of the inferred type.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md, and
//! cgp-knowledge-base/cgp/reference/attributes/impl_generics.md for the other attribute.

use core::fmt::Display;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: FormatMessage,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}

#[cgp_fn]
#[handle_error]
#[impl_generics(Name: Display)]
pub fn check_name_length(&self, #[implicit] name: &Name, limit: usize) -> Result<usize, Error> {
    let length = name.to_string().len();
    if length <= limit {
        Ok(length)
    } else {
        Err(raise_error!("name {name} is longer than {limit}"))
    }
}

// Property: beside `#[impl_generics]`, the trait does not take a parameter for `Name`, which the
// impl infers from the `name` field, and the message formats the implicit argument of that type.
// Concern: `#[handle_error]` and `#[impl_generics]` both change the generated impl, its bounds and
// its generic list, and the message formats an implicit argument whose type only the impl names.
// Handled: the host adds `#[handle_error]`'s bounds to the impl's `where` clause beside the `Name`
// parameter, and binds the implicit argument at the start of the body, before the message reads it.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target, and
// `#[impl_generics]`' own tests in `generic_components`.
// Reaches: a limit of 3 passes a three-letter name and fails a longer one, so both arms run.
#[test]
fn messages_format_an_implicit_argument_of_an_impl_generic_type() {
    let short = App {
        name: "Ann".to_owned(),
    };
    let long = App {
        name: "Bartholomew".to_owned(),
    };

    assert_eq!(short.check_name_length(3), Ok(3));
    assert_eq!(
        long.check_name_length(3),
        Err("name Bartholomew is longer than 3".to_owned())
    );
}
