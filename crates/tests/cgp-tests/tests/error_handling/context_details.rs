//! A higher-order raiser with a context reads the context that raised a message and adds a detail
//! from it, here a session ID, before deferring to `DisplayError`. The context borrows its
//! configuration, which the message's higher-ranked bound allows.
//!
//! See cgp-knowledge-base/cgp/concepts/modular-error-handling.md.

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent,
};
use cgp::extra::error::{DisplayError, ReturnError};
use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasSession {
    fn session(&self) -> &str;
}

/// Prefixes each message with the raising context's session, then raises it through `Inner`.
#[cgp_impl(new WithSession<Inner>)]
#[uses(HasSession)]
#[use_type(HasErrorType.Error)]
impl<'a, Inner> ErrorRaiserWithContext<FormattedArguments<'a>>
where
    Inner: for<'b> ErrorRaiser<Self, FormattedArguments<'b>>,
{
    fn raise_error_with_context(&self, message: FormattedArguments<'a>) -> Error {
        Inner::raise_error(FormattedArguments::new(format_args!(
            "[session {}] {}",
            self.session(),
            message.arguments
        )))
    }
}

#[derive(HasField)]
pub struct App<'a> {
    pub session: String,
    pub config: &'a str,
}

delegate_components! {
    <'a> App<'a> {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: ReturnError,
        ErrorRaiserWithContextComponent: WithSession<DisplayError>,
        @ErrorRaiserComponent.<'m> FormattedArguments<'m>: DisplayError,
    }
}

#[cgp_fn]
#[handle_error]
pub fn read_entry(&self, config: &str, key: &str) -> Result<String, Error> {
    config
        .lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
        .map(str::to_owned)
        .ok_or_else(|| raise_error!("no entry {key:?}"))
}

// Property: for every message m that a `#[handle_error]` function with a receiver raises on a
//   context c, with `ErrorRaiserWithContextComponent` wired to `WithSession<DisplayError>`, the
//   error is "[session S] " followed by m's text, where S is c's session.
// Relies on: `DisplayError` raising a message as its text through the `String` raiser
//   (`display_error_messages.rs`), and the magic method passing the function's receiver as the
//   context.
// Reaches: the key is missing from the configuration, so `ok_or_else` raises the message. The
//   function takes the configuration as an argument, since neither an `#[implicit]` argument nor a
//   getter reads the borrowed `&'a str` field.
// Concern: the context borrows its configuration, and the bound the magic method adds,
//   `for<'m> CanRaiseErrorWithContext<FormattedArguments<'m>>`, could require a `'static` context.
// Handled: the bound quantifies over the message's lifetime alone, so it holds for `App<'a>`.
// Concern: the provider builds a new message whose `format_args!` lives shorter than the impl's
//   `'a`; an inner bound on `'a` rather than a higher-ranked one fails to borrow-check (`E0716`).
// Handled: the inner bound is `for<'b>`, so the new message may live as briefly as the call.
#[test]
fn raiser_adds_the_session_from_a_borrowing_context() {
    let config = String::from("port=8080");
    let app = App {
        session: String::from("s-42"),
        config: &config,
    };

    assert_eq!(
        app.read_entry(app.config, "port").ok().as_deref(),
        Some("8080")
    );

    let error = app.read_entry(app.config, "host").unwrap_err();
    assert_eq!(error, "[session s-42] no entry \"host\"");
}
