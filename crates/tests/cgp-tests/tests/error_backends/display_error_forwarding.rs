//! `cgp-error-extra`'s `DisplayError` formats a source error or a detail with `Display` and
//! forwards the text as a `String` to the context's own `String` raiser or wrapper, here anyhow's.
//! The original value is not kept.
//!
//! See cgp-knowledge-base/projects/error/cgp-error-anyhow/testing.md.

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::extra::error::DisplayError;
use cgp::prelude::*;
use cgp_error_anyhow::{DisplayAnyhowError, RaiseAnyhowError, UseAnyhowError};

pub struct App;

delegate_components! {
    App {
        open { ErrorRaiserComponent, ErrorWrapperComponent };

        ErrorTypeProviderComponent: UseAnyhowError,
        @ErrorRaiserComponent.String: DisplayAnyhowError,
        @ErrorRaiserComponent.ParseIntError: DisplayError,
        @ErrorWrapperComponent.String: RaiseAnyhowError,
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
// Relies on: `DisplayAnyhowError` raising a `String` as a one-link message, and `RaiseAnyhowError`
//   wrapping a `String` as context, which `anyhow_formatting.rs` and `anyhow_raise_and_wrap.rs`
//   pin.
// Reaches: `ParseIntError` and `u32` are wired to `DisplayError` alone, so each call takes the
//   formatting path; `ParseIntError` is also a standard error, so a kept source would show in the
//   chain.
#[test]
fn test_display_error_forwarding() {
    let source = "http".parse::<u16>().unwrap_err();
    let error = App::raise_error(source);
    assert_eq!(format!("{error}"), "invalid digit found in string");
    // The message was formatted, so the `ParseIntError` is not kept behind it.
    assert_eq!(error.chain().count(), 1);
    assert!(error.downcast_ref::<ParseIntError>().is_none());

    let error = App::wrap_error(error, 8080u32);
    assert_eq!(format!("{error}"), "8080");
    assert_eq!(format!("{error:#}"), "8080: invalid digit found in string");
}
