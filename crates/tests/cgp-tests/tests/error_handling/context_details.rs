//! A higher-order raiser keyed on `ArgumentsWithContext` reads the context that raised a message
//! and adds a detail from it, here a session ID, before deferring to a backend's raiser. The
//! context borrows its configuration, which the message's higher-ranked bound allows.
//!
//! See cgp-knowledge-base/cgp/concepts/modular-error-handling.md.

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowError};

#[cgp_auto_getter]
pub trait HasSession {
    fn session(&self) -> &str;
}

/// Prefixes each message with the raising context's session, then raises it through `Inner`.
#[cgp_impl(new WithSession<Inner>)]
#[uses(HasSession)]
#[use_type(HasErrorType.Error)]
impl<'a, Inner> ErrorRaiser<ArgumentsWithContext<'a, Self>>
where
    Inner: for<'b> ErrorRaiser<Self, ArgumentsWithContext<'b, Self>>,
{
    fn raise_error(message: ArgumentsWithContext<'a, Self>) -> Error {
        let context = message.context;
        Inner::raise_error(ArgumentsWithContext::new(
            context,
            format_args!("[session {}] {}", context.session(), message.arguments),
        ))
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

        ErrorTypeProviderComponent: UseAnyhowError,
        ErrorWrapperComponent: RaiseAnyhowError,
        @ErrorRaiserComponent.<'m> ArgumentsWithContext<'m, App<'a>>: WithSession<RaiseAnyhowError>,
        @ErrorRaiserComponent.<'m> FormattedArguments<'m>: RaiseAnyhowError,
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

// Property: for every message m that a `#[handle_error]` function of a context c raises, with
//   `ArgumentsWithContext` wired to `WithSession<RaiseAnyhowError>`, the error's text is
//   "[session S] " followed by m's text, where S is c's session.
// Relies on: `RaiseAnyhowError` raising a message as its text (`error_backends`'
//   `formatted_messages.rs`), and the magic method passing the function's context in the message.
// Reaches: the key is missing from the configuration, so `ok_or_else` raises the message. The
//   function takes the configuration as an argument, since neither an `#[implicit]` argument nor a
//   getter reads the borrowed `&'a str` field.
// Concern: the context borrows its configuration, and the bound the magic method adds,
//   `for<'m> CanRaiseError<ArgumentsWithContext<'m, Self>>`, could require a `'static` context.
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
    assert_eq!(format!("{error}"), "[session s-42] no entry \"host\"");
}
