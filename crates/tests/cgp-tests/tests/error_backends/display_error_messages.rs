//! `cgp-error-extra`'s `DisplayError` formats a message of `#[handle_error]`, an
//! `ArgumentsWithContext` or a `FormattedArguments`, into its text and forwards the text to the
//! context's own `String` raiser or wrapper, so a context whose error is a `String` raises
//! formatted messages through it.
//!
//! See cgp-knowledge-base/cgp/reference/providers/error_providers.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::extra::error::{DisplayError, ReturnError};
use cgp::prelude::*;
use cgp_error_anyhow::{DisplayAnyhowError, RaiseAnyhowError, UseAnyhowError};

/// A context whose error is the message itself.
pub struct StringApp;

delegate_components! {
    StringApp {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: ReturnError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
        @ErrorRaiserComponent.<'a> ArgumentsWithContext<'a, StringApp>: DisplayError,
    }
}

check_components! {
    StringApp {
        ErrorRaiserComponent: [
            String,
            FormattedArguments<'static>,
            ArgumentsWithContext<'static, StringApp>,
        ],
    }
}

/// A context whose `String` wrapper adds anyhow context, so the test can observe the wrapping.
pub struct AnyhowApp;

delegate_components! {
    AnyhowApp {
        open { ErrorRaiserComponent, ErrorWrapperComponent };

        ErrorTypeProviderComponent: UseAnyhowError,
        @ErrorRaiserComponent.String: DisplayAnyhowError,
        @ErrorWrapperComponent.String: RaiseAnyhowError,
        @ErrorWrapperComponent.<'a> FormattedArguments<'a>: DisplayError,
        @ErrorWrapperComponent.<'a> ArgumentsWithContext<'a, AnyhowApp>: DisplayError,
    }
}

check_components! {
    AnyhowApp {
        ErrorRaiserComponent: String,
        ErrorWrapperComponent: [
            String,
            FormattedArguments<'static>,
            ArgumentsWithContext<'static, AnyhowApp>,
        ],
    }
}

// Property: for every formatted message m, of either message type, raising m through
//   `DisplayError` gives what the context's `String` raiser gives for m's text, and wrapping with
//   m gives what the `String` wrapper gives for m's text.
// Relies on: `ReturnError` returning a `String` as the error, `DisplayAnyhowError` raising a
//   `String` as a one-link message, and `RaiseAnyhowError` wrapping a `String` as context, which
//   `display_error_forwarding.rs` relies on as well.
// Reaches: each message type is wired to `DisplayError` alone, and neither implements `Display`,
//   so each call takes `DisplayError`'s `IsUnimplemented` conversion.
#[test]
fn test_display_error_formats_messages() {
    let code = 7;

    let error = StringApp::raise_error(FormattedArguments::new(format_args!("code {code}")));
    assert_eq!(error, "code 7", "FormattedArguments");
    let error = StringApp::raise_error(ArgumentsWithContext::new(
        &StringApp,
        format_args!("code {code}"),
    ));
    assert_eq!(error, "code 7", "ArgumentsWithContext");

    let error = AnyhowApp::raise_error(String::from("disk full"));
    let error = AnyhowApp::wrap_error(error, FormattedArguments::new(format_args!("step {code}")));
    let error = AnyhowApp::wrap_error(
        error,
        ArgumentsWithContext::new(&AnyhowApp, format_args!("run {code}")),
    );
    assert_eq!(format!("{error:#}"), "run 7: step 7: disk full");
}
