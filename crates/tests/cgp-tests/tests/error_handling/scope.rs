//! The rewrite changes a magic method inside a macro body, and keeps as written what is not a magic
//! method: a nested item's own macros and a call through a path.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

pub struct App;

#[derive(Debug)]
pub struct Failure;

#[cgp_impl(new FormatMessage)]
impl ErrorRaiser<Failure> for App {
    fn raise_error(_failure: Failure) -> String {
        "failure".to_owned()
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: FormatMessage,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}

fn check(ok: bool) -> Result<u32, Failure> {
    if ok { Ok(1) } else { Err(Failure) }
}

/// The user's own `raise_error!`, which a nested item can still call.
macro_rules! raise_error {
    ($message:literal) => {
        $message.to_owned()
    };
}

/// A type with a method named like a magic method.
pub struct Wrapper;

impl Wrapper {
    pub fn wrap_error(&self, detail: &str) -> String {
        format!("wrapped {detail}")
    }
}

#[cgp_fn]
#[handle_error]
pub fn collect(&self, ok: bool) -> Result<Vec<u32>, Error> {
    Ok(vec![check(ok).raise_error::<Failure>()?, 2])
}

#[cgp_fn]
#[handle_error]
pub fn describe(&self) -> Result<String, Error> {
    fn nested() -> String {
        raise_error!("from the nested item")
    }

    Ok(format!(
        "{} and {}",
        nested(),
        Wrapper::wrap_error(&Wrapper, "by path")
    ))
}

// Property: a magic method inside a macro body that parses as expressions is rewritten.
// Concern: an earlier draft of the visitor left `vec![r.raise_error()]` as a call to a method that
// does not exist.
// Handled: `visit_macro_mut` rewrites a magic method inside a macro body that parses as
// comma-separated expressions.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn magic_methods_in_macro_bodies_are_rewritten() {
    assert_eq!(App.collect(true), Ok(vec![1, 2]));
    assert_eq!(App.collect(false), Err("failure".to_owned()));
}

// Property: a nested item keeps its own `raise_error!`, and a call through a path stays the
// call of the type's own method.
// Concern: an earlier draft of the visitor rewrote `raise_error!` in a nested `fn`, whose expansion
// then named the outer `Self` and `self` (`E0401`, `E0434`).
// Handled: the visitor skips nested items, so the nested `fn` calls the user's `raise_error!`.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn nested_items_and_path_calls_stay_as_written() {
    assert_eq!(
        App.describe(),
        Ok("from the nested item and wrapped by path".to_owned()),
    );
}
