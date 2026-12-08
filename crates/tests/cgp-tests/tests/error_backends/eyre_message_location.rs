//! A formatted message raised through `RaiseEyreError` records the line that called
//! `raise_error`, as a standard error does: the message's conversion into a report is
//! `#[track_caller]` too, so the location passes through it to eyre.
//!
//! See cgp-knowledge-base/projects/error/cgp-error-eyre/testing.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::prelude::*;
use cgp_error_eyre::{Error, RaiseEyreError, UseEyreError};

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseEyreError,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseEyreError,
    }
}

/// The `file:line` the default handler prints under `Location:`, without the column.
fn location(error: &Error) -> String {
    let debug = format!("{error:?}");
    let located = debug
        .split("Location:\n")
        .nth(1)
        .unwrap_or_else(|| panic!("no location in report: {debug}"));
    let location = located.lines().next().unwrap().trim();
    location.rsplit_once(':').unwrap().0.to_owned()
}

fn here(line: u32) -> String {
    format!("{}:{line}", file!())
}

// Property: for both message types m, the report that `RaiseEyreError` builds from m records the
//   line of the `raise_error` call.
// Relies on: `#[track_caller]` on `CanRaiseError::raise_error`, which `eyre_location.rs` pins for
//   standard errors.
// Concern: the message's conversion is a function between the provider and eyre, so without
//   `#[track_caller]` on `IntoEyreReport::into_eyre_report` the location would be a line in the
//   backend crate.
// Handled: `into_eyre_report` is `#[track_caller]` in its trait declaration, which every impl
//   inherits, and `eyre::Report::msg` records `Location::caller()`.
#[test]
fn test_eyre_message_location() {
    let line = line!() + 1;
    let error = App::raise_error(FormattedArguments::new(format_args!("bad input")));
    assert_eq!(location(&error), here(line), "FormattedArguments");

    let line = line!() + 1;
    let error = App::raise_error(ArgumentsWithContext::new(&App, format_args!("bad input")));
    assert_eq!(location(&error), here(line), "ArgumentsWithContext");

    // Wrapping with a message keeps the location where the report was first built.
    let error = App::wrap_error(error, FormattedArguments::new(format_args!("while saving")));
    assert_eq!(location(&error), here(line), "wrapped");
}
