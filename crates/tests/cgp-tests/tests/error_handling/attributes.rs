//! An attribute on a magic call acts as it does on a plain call: a `#[cfg]` removes the call, and
//! a lint level covers it.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

// A lint level that does not arrive at the generated code fails the build of this file.
#![deny(unused_must_use, unfulfilled_lint_expectations)]

use core::sync::atomic::{AtomicU32, Ordering};

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContextComponent,
    RaiseErrorWithoutContext, WrapErrorWithoutContext,
};
use cgp::prelude::*;

pub struct App;

#[derive(Debug)]
pub struct Failure;

#[cgp_impl(new FormatError)]
impl ErrorRaiser<Failure> for App {
    fn raise_error(_: Failure) -> String {
        "failure".to_owned()
    }
}

#[cgp_impl(FormatError)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

#[cgp_impl(FormatError)]
impl<'a> ErrorWrapper<FormattedArguments<'a>> for App {
    fn wrap_error(error: String, detail: FormattedArguments<'a>) -> String {
        format!("{}: {error}", detail.arguments)
    }
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        ErrorWrapperComponent: FormatError,
        @ErrorRaiserComponent.Failure: FormatError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: FormatError,
        VerifierComponent: VerifyTwice,
    }
}

/// Counts the calls that run.
#[derive(Default)]
pub struct Runs(AtomicU32);

impl Runs {
    fn count(&self) -> u32 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn fail(&self) -> Result<u32, Failure> {
        self.count();
        Err(Failure)
    }

    fn fail_as<Error>(&self, error: Error) -> Result<u32, Error> {
        self.count();
        Err(error)
    }

    fn total(&self) -> u32 {
        self.0.load(Ordering::SeqCst)
    }
}

// Each function below has a call that stays beside the same call under `#[cfg(false)]`, so a count
// of one shows that the first ran and the second is gone.

#[cgp_fn]
#[handle_error]
pub fn raise(&self, runs: &Runs) {
    #[cfg(true)]
    let _ = runs.fail().raise_error::<Failure>();
    #[cfg(false)]
    runs.fail().raise_error::<Failure>();
}

#[cgp_fn]
#[handle_error]
pub fn wrap(&self, runs: &Runs, error: Error)
where
    Error: Clone,
{
    #[cfg(true)]
    let _ = runs.fail_as(error.clone()).wrap_error("outer");
    #[cfg(false)]
    runs.fail_as(error).wrap_error("outer");
}

#[cgp_fn]
#[handle_error]
pub fn raise_and_wrap(&self, runs: &Runs) {
    #[cfg(true)]
    let _ = runs.fail().raise_and_wrap_error::<Failure>("outer");
    #[cfg(false)]
    runs.fail().raise_and_wrap_error::<Failure>("outer");
}

#[cgp_fn]
#[handle_error]
pub fn message(&self, runs: &Runs) {
    #[cfg(true)]
    raise_error!("run {}", runs.count());
    #[cfg(false)]
    raise_error!("run {}", runs.count());
}

#[cgp_fn]
#[handle_error]
pub fn chain(&self, runs: &Runs) {
    #[cfg(true)]
    runs.fail().raise_error::<Failure>().ok();
    #[cfg(false)]
    runs.fail().raise_error::<Failure>().ok();
}

#[cgp_component(Verifier)]
pub trait CanVerify {
    fn verify(&self, runs: &Runs);
}

#[cgp_impl(new VerifyTwice)]
#[handle_error]
impl Verifier {
    fn verify(&self, runs: &Runs) {
        #[cfg(true)]
        let _ = runs.fail().raise_error::<Failure>();
        #[cfg(false)]
        runs.fail().raise_error::<Failure>();
    }
}

#[cgp_module]
#[handle_error]
pub mod checks {
    use super::{Failure, Runs};

    pub fn check(&self, runs: &Runs) {
        #[cfg(true)]
        let _ = runs.fail().raise_error::<Failure>();
        #[cfg(false)]
        runs.fail().raise_error::<Failure>();
    }
}

/// How often the calls of `body` ran.
fn total(body: impl FnOnce(&Runs)) -> u32 {
    let runs = Runs::default();
    body(&runs);
    runs.total()
}

// Property: for each magic call as a statement, and in each host, a call under a `#[cfg]` that is
//   off does not run.
// Relies on: `cgp-macro-tests`' `error_handling_desugar/attributes.rs`, by which the attribute
//   stands on the expansion.
// Concern: the attributes were lost, so such a call ran in every configuration without an error.
// Handled: the visitor gives the attributes to the expansion.
#[test]
fn statement_that_is_configured_out_does_not_run() {
    assert_eq!(total(|runs| App.raise(runs)), 1, "raise_error");
    assert_eq!(total(|runs| App.wrap(runs, String::new())), 1, "wrap_error");
    assert_eq!(
        total(|runs| App.raise_and_wrap(runs)),
        1,
        "raise_and_wrap_error"
    );
    assert_eq!(total(|runs| App.message(runs)), 1, "raise_error!");
    assert_eq!(total(|runs| App.chain(runs)), 1, "a chain");
    assert_eq!(total(|runs| App.verify(runs)), 1, "a provider");
    assert_eq!(total(|runs| App.check(runs)), 1, "a module");
}

fn only<Value>(value: Value) -> Value {
    value
}

#[cgp_fn]
#[handle_error]
pub fn elements(&self, runs: &Runs) -> (usize, Result<u32, Error>) {
    let array = [
        runs.fail().raise_error::<Failure>(),
        #[cfg(false)]
        runs.fail().raise_error::<Failure>(),
    ];
    let tuple: (usize, _) = (
        array.len(),
        #[cfg(false)]
        raise_error!("removed {}", runs.count()),
        #[cfg(true)]
        runs.fail().raise_error::<Failure>(),
    );
    let argument = only(
        #[cfg(false)]
        runs.fail().raise_error::<Failure>(),
        tuple.1,
    );
    (tuple.0, argument)
}

// Property: for an element of an array or a tuple and an argument of a call, one under a `#[cfg]`
//   that is off is gone, as its type and the number of the calls show.
#[test]
fn element_that_is_configured_out_is_gone() {
    let runs = Runs::default();
    assert_eq!(App.elements(&runs), (1, Err("failure".to_owned())));
    assert_eq!(runs.total(), 2);
}

#[cgp_fn]
#[handle_error]
pub fn lints(&self, runs: &Runs) -> Result<u32, Error> {
    #[allow(unused_must_use)]
    runs.fail().raise_error::<Failure>();
    #[expect(unused_must_use)]
    runs.fail().raise_error::<Failure>();
    #[expect(unused_must_use)]
    runs.fail().raise_and_wrap_error::<Failure>("outer");
    #[expect(unused_variables)]
    runs.fail()
        .map(|value| {
            let unused = value;
            value + 1
        })
        .raise_error::<Failure>()
}

// Property: a lint level on a magic call covers its expansion, as a statement and as a tail, and
//   the call still runs.
// Reaches: each statement drops a `Result`, and the tail has an unused variable. This file denies
//   the first lint and an `#[expect]` that covers nothing, so it compiles only when each level
//   arrives.
#[test]
fn lint_level_covers_the_expansion() {
    let runs = Runs::default();
    assert_eq!(App.lints(&runs), Err("failure".to_owned()));
    assert_eq!(runs.total(), 4);
}
