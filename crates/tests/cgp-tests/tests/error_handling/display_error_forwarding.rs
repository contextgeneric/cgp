//! `cgp-error-extra`'s `DisplayError` formats a source error or a detail with `Display` and
//! forwards the text as a `String` to the context's own `String` raiser or wrapper.
//!
//! See cgp-knowledge-base/cgp/reference/providers/error_providers.md.

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::extra::error::DisplayError;
use cgp::prelude::*;

use self::providers::{MarkRaised, PrefixDetail};

/// The test's own providers, kept in a module of their own. The context also implements their
/// provider traits, so importing those traits here would make the context's `raise_error` and
/// `wrap_error` calls below ambiguous.
mod providers {
    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserComponent, ErrorWrapper, ErrorWrapperComponent,
    };
    use cgp::prelude::*;

    /// Raises a `String` as `"raised: {source}"`, so a test can tell an error that passed through
    /// the context's `String` raiser from the bare text.
    #[cgp_impl(new MarkRaised)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorRaiser<String> {
        fn raise_error(source: String) -> Error {
            format!("raised: {source}")
        }
    }

    /// Wraps a `String` error with a `String` detail as `"{detail}: {error}"`.
    #[cgp_impl(new PrefixDetail)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorWrapper<String> {
        fn wrap_error(error: Error, detail: String) -> Error {
            format!("{detail}: {error}")
        }
    }
}

pub struct App;

delegate_components! {
    App {
        open { ErrorRaiserComponent, ErrorWrapperComponent };

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: MarkRaised,
        @ErrorRaiserComponent.ParseIntError: DisplayError,
        @ErrorWrapperComponent.String: PrefixDetail,
        @ErrorWrapperComponent.u32: DisplayError,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: [String, ParseIntError],
        ErrorWrapperComponent: [String, u32],
    }
}

// Property: for all e: Display, raising e through `DisplayError` gives the error that the
//   context's `String` raiser gives for `e.to_string()`, and for all d: Display, wrapping with d
//   through `DisplayError` gives what the `String` wrapper gives for `d.to_string()`.
// Relies on: `MarkRaised` raising a `String` as `"raised: {source}"` and `PrefixDetail` wrapping as
//   `"{detail}: {error}"`, both plain on reading.
// Reaches: `ParseIntError` and `u32` are wired to `DisplayError` alone, so each call takes the
//   formatting path. The `"raised: "` prefix shows that the text reached the context's own `String`
//   raiser rather than becoming the error directly.
#[test]
fn test_display_error_forwarding() {
    let source = "http".parse::<u16>().unwrap_err();
    let error = App::raise_error(source);
    assert_eq!(error, "raised: invalid digit found in string");

    let error = App::wrap_error(error, 8080u32);
    assert_eq!(error, "8080: raised: invalid digit found in string");
}
