//! Every raise and wrap a magic method makes records the line of the magic method's call as its
//! `#[track_caller]` location, for both halves of `.raise_and_wrap_error`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use core::panic::Location;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
    RaiseErrorWithoutContext, WrapErrorWithoutContext,
};
use cgp::prelude::*;

pub struct App;

/// The lines where an error was raised and, if it was, wrapped.
#[derive(Debug, PartialEq)]
pub struct Located {
    pub raised: u32,
    pub wrapped: Option<u32>,
}

#[derive(Debug)]
pub struct Failure;

#[cgp_impl(new RecordRaise)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(_message: FormattedArguments<'a>) -> Located {
        Located {
            raised: Location::caller().line(),
            wrapped: None,
        }
    }
}

#[cgp_impl(RecordRaise)]
impl ErrorRaiser<Failure> for App {
    fn raise_error(_failure: Failure) -> Located {
        Located {
            raised: Location::caller().line(),
            wrapped: None,
        }
    }
}

#[cgp_impl(new RecordWrap)]
impl<'a> ErrorWrapper<FormattedArguments<'a>> for App {
    fn wrap_error(error: Located, _detail: FormattedArguments<'a>) -> Located {
        Located {
            raised: error.raised,
            wrapped: Some(Location::caller().line()),
        }
    }
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        ErrorTypeProviderComponent: UseType<Located>,
        ErrorWrapperComponent: RecordWrap,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: RecordRaise,
        @ErrorRaiserComponent.Failure: RecordRaise,
    }
}

fn fail() -> Result<(), Failure> {
    Err(Failure)
}

// Each function returns its result beside the line of its magic method, which follows the
// `line!()`.

#[cgp_fn]
#[handle_error]
pub fn raise_with_macro(&self) -> (Result<(), Error>, u32) {
    let line = line!() + 1;
    let result = Err(raise_error!("failed"));
    (result, line)
}

#[cgp_fn]
#[handle_error]
pub fn raise_with_method(&self) -> (Result<(), Error>, u32) {
    let line = line!() + 1;
    let result = fail().raise_error::<Failure>();
    (result, line)
}

#[cgp_fn]
#[handle_error]
pub fn raise_then_wrap(&self) -> (Result<(), Error>, u32) {
    let raised = fail().raise_error::<Failure>();
    let line = line!() + 1;
    let result = raised.wrap_error("while running");
    (result, line)
}

#[cgp_fn]
#[handle_error]
pub fn raise_and_wrap(&self) -> (Result<(), Error>, u32) {
    let line = line!() + 1;
    let result = fail().raise_and_wrap_error::<Failure>("while running");
    (result, line)
}

// Property: the location of every raise and wrap is the line of the magic method's call.
// Relies on: `#[track_caller]` on `CanRaiseError`, `CanWrapError`, and the traits with a context,
// which every provider impl and forwarding impl inherits (`cgp-error-eyre`'s `eyre_location.rs`, in
// `cgp-crates`), `RaiseErrorWithoutContext` and `WrapErrorWithoutContext` included.
// Concern: an earlier draft of the visitor reported the `#[cgp_fn]` attribute's line for
// `raise_error!` and `.wrap_error`, and a line of `core`'s `result.rs` for `.raise_error()`,
// through `map_err`.
// Handled: the expansion calls the `#[track_caller]` error traits directly, without `map_err`.
// Concern: a top-level re-span leaves a call nested in a `match` arm on the attribute's line, so
// these tests are the first check of the deep re-span's spans.
// Handled: `override_synthesized_span_deep` recurses into every group and moves each synthesized
// token onto the call's `.` or `!`.
#[test]
fn every_raise_and_wrap_records_the_line_of_its_call() {
    let (result, line) = App.raise_with_macro();
    assert_eq!(
        result,
        Err(Located {
            raised: line,
            wrapped: None
        }),
        "raise_error!"
    );

    let (result, line) = App.raise_with_method();
    assert_eq!(
        result,
        Err(Located {
            raised: line,
            wrapped: None
        }),
        ".raise_error"
    );

    let (result, line) = App.raise_then_wrap();
    assert_eq!(
        result,
        Err(Located {
            raised: line - 2,
            wrapped: Some(line),
        }),
        ".wrap_error keeps the raise's line and records its own",
    );

    let (result, line) = App.raise_and_wrap();
    assert_eq!(
        result,
        Err(Located {
            raised: line,
            wrapped: Some(line),
        }),
        "both halves of .raise_and_wrap_error",
    );
}

#[cgp_component(Runner)]
#[use_type(HasErrorType.Error)]
pub trait CanRun {
    fn run_raise(&self) -> (Result<(), Error>, u32);

    fn run_raise_and_wrap(&self) -> (Result<(), Error>, u32);
}

#[cgp_impl(new RunAndFail)]
#[handle_error]
impl Runner {
    fn run_raise(&self) -> (Result<(), Error>, u32) {
        let line = line!() + 1;
        let result = Err(raise_error!("failed"));
        (result, line)
    }

    fn run_raise_and_wrap(&self) -> (Result<(), Error>, u32) {
        let line = line!() + 1;
        let result = fail().raise_and_wrap_error::<Failure>("while running");
        (result, line)
    }
}

delegate_components! {
    App {
        RunnerComponent: RunAndFail,
    }
}

// Property: in `#[cgp_impl]`, the location of every raise and wrap in a provider is the line of
// the magic method's call.
// Relies on: the same `#[track_caller]` chain as the `#[cgp_fn]` test above.
// Reaches: `fail` always returns `Err`, so both halves of `.raise_and_wrap_error` run.
// Concern: the provider rewrite replaces `self` and `Self` after the visitor runs, and could move
// the call's tokens off the magic method's line.
// Handled: the visitor emits the context type rather than `Self`, so the provider rewrite finds no
// `Self` in a call to replace, and each call keeps the magic method's spans.
#[test]
fn every_raise_and_wrap_in_a_provider_records_the_line_of_its_call() {
    let (result, line) = App.run_raise();
    assert_eq!(
        result,
        Err(Located {
            raised: line,
            wrapped: None
        }),
        "raise_error! in a provider"
    );

    let (result, line) = App.run_raise_and_wrap();
    assert_eq!(
        result,
        Err(Located {
            raised: line,
            wrapped: Some(line),
        }),
        "both halves of .raise_and_wrap_error in a provider",
    );
}
