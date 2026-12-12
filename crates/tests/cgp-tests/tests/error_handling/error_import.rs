//! `#[handle_error]` imports the context's error type as `Error` only when the function lacks that
//! import, so a function that imports it itself, plainly, pinned, or under another alias, keeps
//! its own import beside the attribute.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md, and
//! cgp-knowledge-base/cgp/reference/attributes/handle_error.md for the user-facing rules.

use cgp::core::error::{
    ErrorRaiserWithContext, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
};
use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiserWithContext<FormattedArguments<'a>> for App {
    fn raise_error_with_context(&self, message: FormattedArguments<'a>) -> String {
        format!("[{}] {}", self.name, message.arguments)
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: FormatMessage,
    }
}

#[cgp_fn]
#[handle_error]
#[use_type(HasErrorType.Error)]
pub fn fail_with_plain_import(&self) -> Result<(), Error> {
    Err(raise_error!("plain"))
}

#[cgp_fn]
#[handle_error]
#[use_type(HasErrorType.Error as AppError)]
pub fn fail_with_aliased_import(&self) -> Result<(), AppError> {
    Err(raise_error!("aliased"))
}

#[cgp_fn]
#[handle_error]
#[use_type(HasErrorType.{Error = String})]
pub fn fail_with_pinned_import(&self) -> Result<(), Error> {
    let error: String = raise_error!("pinned");
    Err(error)
}

// Property: for all `#[cgp_fn]` functions that import `HasErrorType.Error` themselves, plainly,
// pinned, or under another alias, `#[handle_error]` does not add a second import, and the magic
// methods raise through the context's error type.
// Relies on: the postcondition of `add_error_import` and its unit test in `cgp-macro-tests`.
// Reaches: each function compiles only when the attribute does not add a second import, and calls
// `raise_error!`, whose raiser formats the message with the context's name.
// Concern: the attribute once added its import unconditionally, so each of these functions failed
// with "Multiple abstract types cannot share the same identifier or alias".
// Handled: `add_error_import` leaves an item's own import of the error type in place and adds none.
#[test]
fn explicit_error_imports_work_beside_the_attribute() {
    let app = App {
        name: "app".to_owned(),
    };

    assert_eq!(app.fail_with_plain_import(), Err("[app] plain".to_owned()));
    assert_eq!(
        app.fail_with_aliased_import(),
        Err("[app] aliased".to_owned())
    );
    assert_eq!(
        app.fail_with_pinned_import(),
        Err("[app] pinned".to_owned())
    );
}
