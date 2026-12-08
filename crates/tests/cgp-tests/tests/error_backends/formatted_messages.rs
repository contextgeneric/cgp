//! Each backend's standard-error provider, `RaiseAnyhowError`, `RaiseEyreError`, and
//! `RaiseBoxedStdError`, raises and wraps the formatted messages of `#[handle_error]`,
//! `ArgumentsWithContext` and `FormattedArguments`, under the one-line wiring that also serves
//! standard errors: a raised message becomes an error holding its text, and a wrapping message
//! becomes the outermost message above the wrapped error.
//!
//! See cgp-knowledge-base/projects/error/architecture.md.

use std::io;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::prelude::*;
use cgp_error_std::StringError;

macro_rules! backend_app {
    ($app:ident, $use:ty, $raise:ty) => {
        pub struct $app;

        delegate_components! {
            $app {
                ErrorTypeProviderComponent: $use,
                [ErrorRaiserComponent, ErrorWrapperComponent]: $raise,
            }
        }

        check_components! {
            $app {
                ErrorRaiserComponent: [
                    io::Error,
                    FormattedArguments<'static>,
                    ArgumentsWithContext<'static, $app>,
                ],
                ErrorWrapperComponent: [
                    &'static str,
                    FormattedArguments<'static>,
                    ArgumentsWithContext<'static, $app>,
                ],
            }
        }
    };
}

backend_app!(
    AnyhowApp,
    cgp_error_anyhow::UseAnyhowError,
    cgp_error_anyhow::RaiseAnyhowError
);
backend_app!(
    EyreApp,
    cgp_error_eyre::UseEyreError,
    cgp_error_eyre::RaiseEyreError
);
backend_app!(
    StdApp,
    cgp_error_std::UseBoxedStdError,
    cgp_error_std::RaiseBoxedStdError
);

// Property: for every backend B in {anyhow, eyre, std} and every formatted message m, of either
//   message type, raising m through B's standard-error provider gives a new error holding only m's
//   text: its `{}` is m's text, an anyhow or eyre error has a one-link chain, and a std error is a
//   `StringError` whose message is m's text. Wrapping an error with m makes m's text its `{}` and
//   the first link of its `{:#}`, with the wrapped error's messages after it.
// Relies on: the backends' results for standard errors and `Display` details, which
//   `anyhow_raise_and_wrap.rs`, `eyre_raise_and_wrap.rs`, `std_raise_and_wrap.rs`, and
//   `display_details.rs` pin.
// Reaches: neither message type implements `Error` or `Display`, so both reach the providers'
//   `IsUnimplemented` conversions, and the `io::Error` and `&'static str` the `IsImplemented` ones
//   through the same wiring line.
#[test]
fn test_backends_raise_and_wrap_formatted_messages() {
    let port = 8080;

    let anyhow = AnyhowApp::raise_error(FormattedArguments::new(format_args!(
        "port {port} is taken"
    )));
    assert_eq!(
        format!("{anyhow}"),
        "port 8080 is taken",
        "anyhow, FormattedArguments"
    );
    assert_eq!(
        anyhow.chain().count(),
        1,
        "anyhow, FormattedArguments: no source behind the text"
    );
    let anyhow = AnyhowApp::raise_error(ArgumentsWithContext::new(
        &AnyhowApp,
        format_args!("port {port} is taken"),
    ));
    assert_eq!(
        format!("{anyhow}"),
        "port 8080 is taken",
        "anyhow, ArgumentsWithContext"
    );
    assert_eq!(
        anyhow.chain().count(),
        1,
        "anyhow, ArgumentsWithContext: no source behind the text"
    );
    let anyhow = AnyhowApp::raise_error(io::Error::other("disk full"));
    let anyhow = AnyhowApp::wrap_error(
        anyhow,
        FormattedArguments::new(format_args!("while saving {port}")),
    );
    let anyhow = AnyhowApp::wrap_error(
        anyhow,
        ArgumentsWithContext::new(&AnyhowApp, format_args!("while starting {port}")),
    );
    assert_eq!(format!("{anyhow}"), "while starting 8080");
    assert_eq!(
        format!("{anyhow:#}"),
        "while starting 8080: while saving 8080: disk full"
    );

    let eyre = EyreApp::raise_error(FormattedArguments::new(format_args!(
        "port {port} is taken"
    )));
    assert_eq!(
        format!("{eyre}"),
        "port 8080 is taken",
        "eyre, FormattedArguments"
    );
    assert_eq!(
        eyre.chain().count(),
        1,
        "eyre, FormattedArguments: no source behind the text"
    );
    let eyre = EyreApp::raise_error(ArgumentsWithContext::new(
        &EyreApp,
        format_args!("port {port} is taken"),
    ));
    assert_eq!(
        format!("{eyre}"),
        "port 8080 is taken",
        "eyre, ArgumentsWithContext"
    );
    assert_eq!(
        eyre.chain().count(),
        1,
        "eyre, ArgumentsWithContext: no source behind the text"
    );
    let eyre = EyreApp::raise_error(io::Error::other("disk full"));
    let eyre = EyreApp::wrap_error(
        eyre,
        FormattedArguments::new(format_args!("while saving {port}")),
    );
    let eyre = EyreApp::wrap_error(
        eyre,
        ArgumentsWithContext::new(&EyreApp, format_args!("while starting {port}")),
    );
    assert_eq!(format!("{eyre}"), "while starting 8080");
    assert_eq!(
        format!("{eyre:#}"),
        "while starting 8080: while saving 8080: disk full"
    );

    let std = StdApp::raise_error(FormattedArguments::new(format_args!(
        "port {port} is taken"
    )));
    assert_eq!(
        format!("{std}"),
        "port 8080 is taken",
        "std, FormattedArguments"
    );
    assert_eq!(
        std.downcast_ref::<StringError>()
            .map(|e| e.message.as_str()),
        Some("port 8080 is taken"),
        "std, FormattedArguments: a StringError"
    );
    let std = StdApp::raise_error(ArgumentsWithContext::new(
        &StdApp,
        format_args!("port {port} is taken"),
    ));
    assert_eq!(
        format!("{std}"),
        "port 8080 is taken",
        "std, ArgumentsWithContext"
    );
    assert_eq!(
        std.downcast_ref::<StringError>()
            .map(|e| e.message.as_str()),
        Some("port 8080 is taken"),
        "std, ArgumentsWithContext: a StringError"
    );
    let std = StdApp::raise_error(io::Error::other("disk full"));
    let std = StdApp::wrap_error(
        std,
        FormattedArguments::new(format_args!("while saving {port}")),
    );
    let std = StdApp::wrap_error(
        std,
        ArgumentsWithContext::new(&StdApp, format_args!("while starting {port}")),
    );
    assert_eq!(format!("{std}"), "while starting 8080");
    assert_eq!(
        format!("{std:#}"),
        "while starting 8080: while saving 8080: disk full"
    );
}
