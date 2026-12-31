//! An attribute has the same effect on a magic call as on a plain call: a `#[cfg]` can remove the
//! call, and a lint level applies to it.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

// These lints fail the build of this file when a lint level on a magic call has no effect.
#![deny(unused_must_use, unfulfilled_lint_expectations)]

use core::cell::Cell;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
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

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @ErrorRaiserComponent.Failure: FormatError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: FormatError,
        VerifierComponent: VerifyTwice,
    }
}

/// Counts the calls that run.
#[derive(Default)]
pub struct Runs(Cell<u32>);

impl Runs {
    fn count(&self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }

    fn fail(&self) -> Result<u32, Failure> {
        self.count();
        Err(Failure)
    }
}

// Each body below makes a call twice, the second time under `#[cfg(false)]`. A count of one shows
// that only the first call ran.

#[cgp_fn]
#[handle_error]
pub fn raise(&self, runs: &Runs) {
    let _ = runs.fail().raise_error::<Failure>();
    #[cfg(false)]
    runs.fail().raise_error::<Failure>();
}

#[cgp_fn]
#[handle_error]
pub fn raise_message(&self, runs: &Runs) {
    raise_error!("run {}", runs.count());
    #[cfg(false)]
    raise_error!("run {}", runs.count());
}

#[cgp_component(Verifier)]
pub trait CanVerify {
    fn verify(&self, runs: &Runs);
}

#[cgp_impl(new VerifyTwice)]
#[handle_error]
impl Verifier {
    fn verify(&self, runs: &Runs) {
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
        let _ = runs.fail().raise_error::<Failure>();
        #[cfg(false)]
        runs.fail().raise_error::<Failure>();
    }
}

fn check_runs_once(host: &str, body: impl FnOnce(&Runs)) {
    let runs = Runs::default();
    body(&runs);
    assert_eq!(runs.0.get(), 1, "the calls that ran in {host}");
}

// Property: a statement under a `#[cfg]` that is off does not run, for both kinds of expansion, a
//   `match` and a call, and for each host.
// Relies on: `error_handling_desugar/attributes.rs` in `cgp-macro-tests` checks that the expansion
//   of each magic method has its attributes.
// Concern: an earlier version of the visitor lost the attributes, so such a call ran in every
//   configuration without an error.
// Handled: the visitor gives the expansion the attributes, and the passes that `#[cgp_impl]` and
//   `#[cgp_module]` run after it keep them.
#[test]
fn statement_that_is_configured_out_does_not_run() {
    check_runs_once("a function", |runs| App.raise(runs));
    check_runs_once("a function with `raise_error!`", |runs| {
        App.raise_message(runs)
    });
    check_runs_once("a provider", |runs| App.verify(runs));
    check_runs_once("a module", |runs| App.check(runs));
}

fn only<Value>(value: Value) -> Value {
    value
}

/// The length of an array and the argument that a function received. The `#[cfg]` removes a second
/// element and a second argument.
#[cgp_fn]
#[handle_error]
pub fn elements(&self, runs: &Runs) -> (usize, Result<u32, Error>) {
    let array = [
        runs.fail().raise_error::<Failure>(),
        #[cfg(false)]
        runs.fail().raise_error::<Failure>(),
    ];
    let argument = only(
        #[cfg(false)]
        raise_error!("removed {}", runs.count()),
        runs.fail().raise_error::<Failure>(),
    );
    (array.len(), argument)
}

// Property: a `#[cfg]` that is off removes an element of an array and an argument of a call.
#[test]
fn element_that_is_configured_out_is_gone() {
    let runs = Runs::default();
    assert_eq!(App.elements(&runs), (1, Err("failure".to_owned())));
    assert_eq!(runs.0.get(), 2, "the two elements that stay ran");
}

#[cgp_fn]
#[handle_error]
pub fn lints(&self, runs: &Runs) -> Result<u32, Error> {
    #[expect(unused_must_use)]
    runs.fail().raise_error::<Failure>();
    #[expect(unused_variables)]
    runs.fail()
        .map(|value| {
            let unused = value;
            value + 1
        })
        .raise_error::<Failure>()
}

// Property: a lint level on a magic call applies to its expansion, as a statement and as a tail,
//   and the call still runs.
// Reaches: the statement drops a `Result`, and the tail has an unused variable. This file denies an
//   unfulfilled `#[expect]`, so it compiles only when each level applies.
#[test]
fn lint_level_covers_the_expansion() {
    let runs = Runs::default();
    assert_eq!(App.lints(&runs), Err("failure".to_owned()));
    assert_eq!(runs.0.get(), 2);
}
