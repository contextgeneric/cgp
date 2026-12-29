//! Each general raiser and wrapper serves the component with a context too, so a context names one
//! provider for a source or a detail under both keys. The call with a receiver goes on to the
//! provider that the context wires under the plain key.
//!
//! See cgp-knowledge-base/cgp/reference/providers/error_providers.md.

use core::convert::Infallible;
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent,
};
use cgp::extra::error::{
    DebugError, DiscardDetail, DisplayError, PanicOnError, RaiseFrom, RaiseInfallible, ReturnError,
};
use cgp::prelude::*;

use self::providers::PrefixDetail;

/// The test's own wrapper, in a module of its own, since the contexts implement its provider trait
/// too and importing that trait here would make the calls below ambiguous.
mod providers {
    use cgp::core::error::{ErrorWrapper, ErrorWrapperComponent};
    use cgp::prelude::*;

    /// Wraps a `String` error with a `String` detail as `"{detail}: {error}"`.
    #[cgp_impl(new PrefixDetail)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorWrapper<String> {
        fn wrap_error(error: Error, detail: String) -> Error {
            format!("{detail}: {error}")
        }
    }
}

#[derive(Clone, Debug)]
pub struct Failure;

#[derive(Debug)]
pub struct Fatal;

pub struct App;

delegate_components! {
    App {
        open {
            ErrorRaiserComponent,
            ErrorRaiserWithContextComponent,
            ErrorWrapperComponent,
            ErrorWrapperWithContextComponent,
        };

        ErrorTypeProviderComponent: UseType<String>,

        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].&'static str: RaiseFrom,
        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].String: ReturnError,
        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].Failure: DebugError,
        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].ParseIntError: DisplayError,
        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].Infallible: RaiseInfallible,
        @[ErrorRaiserComponent, ErrorRaiserWithContextComponent].Fatal: PanicOnError,

        @[ErrorWrapperComponent, ErrorWrapperWithContextComponent].Failure: DebugError,
        @[ErrorWrapperComponent, ErrorWrapperWithContextComponent].u32: DisplayError,
        @[ErrorWrapperComponent, ErrorWrapperWithContextComponent].(): DiscardDetail,
        @ErrorWrapperComponent.String: PrefixDetail,
    }
}

// The two raisers without a result to compare: one never runs, and the other panics.
check_components! {
    App {
        ErrorRaiserWithContextComponent: [Infallible, Fatal],
    }
}

/// Raises `source` with a receiver and without one, and checks the error of each.
fn check_raise<Source>(source: fn() -> Source, expected: &str)
where
    App: CanRaiseError<Source> + CanRaiseErrorWithContext<Source>,
{
    assert_eq!(App::raise_error(source()), expected, "without a receiver");
    assert_eq!(
        App.raise_error_with_context(source()),
        expected,
        "with a receiver"
    );
}

/// Wraps the error `"failed"` with `detail`, with a receiver and without one, and checks each.
fn check_wrap<Detail: Clone>(detail: Detail, expected: &str)
where
    App: CanWrapError<Detail> + CanWrapErrorWithContext<Detail>,
{
    let error = "failed".to_owned();
    assert_eq!(
        App::wrap_error(error.clone(), detail.clone()),
        expected,
        "without a receiver"
    );
    assert_eq!(
        App.wrap_error_with_context(error, detail),
        expected,
        "with a receiver"
    );
}

// Property: for every raiser and wrapper P of `cgp::extra::error`, a context that names P for a
//   type under the plain key and under the key with a context gets the same error from a call with
//   a receiver as from one without.
// Reaches: each type has one entry under the key with a context, and the entry names P, so the
//   call resolves only through P's own entry for that component.
#[test]
fn each_provider_serves_both_ways() {
    check_raise(|| "bad input", "bad input");
    check_raise(|| "bad input".to_owned(), "bad input");
    check_raise(|| Failure, "Failure");
    check_raise(
        || "80a".parse::<u16>().unwrap_err(),
        "invalid digit found in string",
    );

    check_wrap(Failure, "Failure: failed");
    check_wrap(7, "7: failed");
    check_wrap((), "failed");
}

/// Names another raiser under the key with a context than under the plain key.
pub struct MixedApp;

delegate_components! {
    MixedApp {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: ReturnError,
        @ErrorRaiserComponent.ParseIntError: DisplayError,
        ErrorRaiserWithContextComponent: DebugError,
    }
}

// Concern: a raiser under the key with a context could be taken for the one that builds the error.
// Handled: its entry forwards to the context's plain raiser, so `DisplayError` builds this one and
//   `DebugError` does not.
#[test]
fn the_plain_raiser_builds_the_error() {
    let error = "80a".parse::<u16>().unwrap_err();
    assert_eq!(
        MixedApp.raise_error_with_context(error),
        "invalid digit found in string"
    );
}
