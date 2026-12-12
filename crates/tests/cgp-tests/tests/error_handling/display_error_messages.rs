//! `cgp-error-extra`'s `DisplayError` formats a message of `#[handle_error]`, an
//! `ArgumentsWithContext` or a `FormattedArguments`, into its text and forwards the text to the
//! context's own `String` raiser or wrapper, so a context whose error is a `String` raises
//! formatted messages through it.
//!
//! See cgp-knowledge-base/cgp/reference/providers/error_providers.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::extra::error::{DisplayError, ReturnError};
use cgp::prelude::*;

use self::providers::PrefixDetail;

/// The test's own provider, kept in a module of its own. The context also implements its provider
/// trait, so importing that trait here would make the context's `wrap_error` calls below
/// ambiguous.
mod providers {
    use cgp::core::error::{ErrorWrapper, ErrorWrapperComponent};
    use cgp::prelude::*;

    /// Wraps a `String` error with a `String` detail as `"{detail}: {error}"`, so a test can see
    /// each wrap in the error's text.
    #[cgp_impl(new PrefixDetail)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorWrapper<String> {
        fn wrap_error(error: Error, detail: String) -> Error {
            format!("{detail}: {error}")
        }
    }
}

/// A context whose error is the message itself.
pub struct StringApp;

delegate_components! {
    StringApp {
        open { ErrorRaiserComponent, ErrorWrapperComponent };

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: ReturnError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
        @ErrorRaiserComponent.<'a> ArgumentsWithContext<'a, StringApp>: DisplayError,
        @ErrorWrapperComponent.String: PrefixDetail,
        @ErrorWrapperComponent.<'a> FormattedArguments<'a>: DisplayError,
        @ErrorWrapperComponent.<'a> ArgumentsWithContext<'a, StringApp>: DisplayError,
    }
}

check_components! {
    StringApp {
        ErrorRaiserComponent: [
            String,
            FormattedArguments<'static>,
            ArgumentsWithContext<'static, StringApp>,
        ],
        ErrorWrapperComponent: [
            String,
            FormattedArguments<'static>,
            ArgumentsWithContext<'static, StringApp>,
        ],
    }
}

// Property: for every formatted message m, of either message type, raising m through
//   `DisplayError` gives what the context's `String` raiser gives for m's text, and wrapping with
//   m gives what the `String` wrapper gives for m's text.
// Relies on: `ReturnError` returning a `String` as the error, and `PrefixDetail` wrapping a
//   `String` as `"{detail}: {error}"`, both plain on reading.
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

    let error = StringApp::raise_error(String::from("disk full"));
    let error = StringApp::wrap_error(error, FormattedArguments::new(format_args!("step {code}")));
    let error = StringApp::wrap_error(
        error,
        ArgumentsWithContext::new(&StringApp, format_args!("run {code}")),
    );
    assert_eq!(error, "run 7: step 7: disk full");
}
