//! A message's arguments run only when the result is an error, inside the function's own body, so
//! `.await` and `?` among them behave as anywhere else in it.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use core::num::ParseIntError;
use core::sync::atomic::{AtomicU32, Ordering};

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
    RaiseErrorWithoutContext, WrapErrorWithoutContext,
};
use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub evaluations: AtomicU32,
}

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

#[cgp_impl(FormatMessage)]
impl ErrorRaiser<ParseIntError> for App {
    fn raise_error(error: ParseIntError) -> String {
        format!("not a number: {error}")
    }
}

#[cgp_impl(new WrapMessage)]
impl<'a> ErrorWrapper<FormattedArguments<'a>> for App {
    fn wrap_error(error: String, detail: FormattedArguments<'a>) -> String {
        format!("{}: {error}", detail.arguments)
    }
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        ErrorTypeProviderComponent: UseType<String>,
        ErrorWrapperComponent: WrapMessage,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: FormatMessage,
        @ErrorRaiserComponent.ParseIntError: FormatMessage,
    }
}

/// Counts its own runs, as a message argument that awaits.
async fn evaluate(evaluations: &AtomicU32) -> u32 {
    evaluations.fetch_add(1, Ordering::SeqCst) + 1
}

#[cgp_fn]
#[handle_error]
pub fn outcome(&self, succeed: bool) -> Result<u32, Error> {
    if succeed {
        Ok(1)
    } else {
        Err(raise_error!("failed"))
    }
}

#[cgp_fn]
#[handle_error]
pub fn parse_number(&self, input: &str) -> Result<u32, Error> {
    input.parse::<u32>().raise_error::<ParseIntError>()
}

#[cgp_fn]
#[async_trait]
#[uses(Outcome)]
#[handle_error]
pub async fn fetch(
    &self,
    #[implicit] evaluations: &AtomicU32,
    succeed: bool,
) -> Result<u32, Error> {
    self.outcome(succeed)
        .wrap_error("after {} evaluations", evaluate(evaluations).await)
}

#[cgp_fn]
#[uses(Outcome, ParseNumber)]
#[handle_error]
pub fn fetch_with_input(&self, input: &str) -> Result<u32, Error> {
    self.outcome(false)
        .wrap_error("input {}", self.parse_number(input)?)
}

fn assert_send<T: Send>(_: &T) {}

// Property: the arguments of a message run only on the error path, and an `.await` among them
// runs inside the function's own `async` body.
// Concern: an earlier draft's `map_err` closure rejected an `.await` with `E0728`, and a call that
// takes the message as an argument would run it on success too.
// Handled: each magic method expands to an inline `match` whose `Err` arm alone builds the
// message, inside the function's own body.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn message_arguments_run_only_on_error() {
    let app = App {
        evaluations: AtomicU32::new(0),
    };

    let future = app.fetch(true);
    assert_send(&future);
    assert_eq!(futures::executor::block_on(future), Ok(1));
    assert_eq!(
        app.evaluations.load(Ordering::SeqCst),
        0,
        "no run on success"
    );

    assert_eq!(
        futures::executor::block_on(app.fetch(false)),
        Err("after 1 evaluations: failed".to_owned()),
    );
    assert_eq!(
        app.evaluations.load(Ordering::SeqCst),
        1,
        "one run on error"
    );
}

// Property: a `?` among a message's arguments returns from the function, as in its body,
// rather than from a closure.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
// Reaches: `outcome(false)` fails, so the message runs; `"seven"` makes its `?` return early.
#[test]
fn question_mark_in_a_message_returns_from_the_function() {
    let app = App {
        evaluations: AtomicU32::new(0),
    };

    assert_eq!(app.fetch_with_input("7"), Err("input 7: failed".to_owned()));
    assert_eq!(
        app.fetch_with_input("seven"),
        Err("not a number: invalid digit found in string".to_owned()),
        "the `?` returns the parse error unwrapped",
    );
}
