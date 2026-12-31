//! A method call after a magic call sees the value that the magic call gives: a `Result` with the
//! abstract error after a magic method, and that error itself after `raise_error!`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use core::cell::Cell;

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
    }
}

fn find(succeed: bool) -> Result<u32, Failure> {
    if succeed { Ok(1) } else { Err(Failure) }
}

/// An ordinary method that every abstract error has, since each implements `Debug`.
pub trait Shown {
    fn shown(&self) -> String;
}

impl<Value: core::fmt::Debug> Shown for Value {
    fn shown(&self) -> String {
        format!("{self:?}")
    }
}

#[cgp_fn]
#[handle_error]
pub fn raise_then_ok(&self, succeed: bool) -> Option<u32> {
    find(succeed).raise_error::<Failure>().ok()
}

#[cgp_fn]
#[handle_error(Failure)]
pub fn raise_listed_then_ok(&self, succeed: bool) -> Option<u32> {
    find(succeed).raise_error().ok()
}

#[cgp_fn]
#[handle_error]
pub fn wrap_then_err(&self, result: Result<u32, Error>) -> Option<Error> {
    result.wrap_error("wrapped").err()
}

#[cgp_fn]
#[handle_error]
pub fn raise_and_wrap_then_is_err(&self, succeed: bool) -> bool {
    find(succeed)
        .raise_and_wrap_error::<Failure>("wrapped")
        .is_err()
}

#[cgp_fn]
#[handle_error]
pub fn message_then_shown(&self, code: u32) -> String {
    raise_error!("code {code}").shown()
}

// Property: for all magic methods and both outcomes, the next method in the chain sees the
//   `Result` that the magic method gives, and the next method after `raise_error!` sees the error.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn ordinary_method_sees_the_value_of_each_magic_call() {
    assert_eq!(App.raise_then_ok(true), Some(1));
    assert_eq!(App.raise_then_ok(false), None);
    assert_eq!(App.raise_listed_then_ok(true), Some(1));
    assert_eq!(App.raise_listed_then_ok(false), None);
    assert_eq!(App.wrap_then_err(Ok(1)), None);
    assert_eq!(
        App.wrap_then_err(Err("inner".to_owned())),
        Some("wrapped: inner".to_owned()),
    );
    assert!(!App.raise_and_wrap_then_is_err(true));
    assert!(App.raise_and_wrap_then_is_err(false));
    assert_eq!(App.message_then_shown(7), "\"code 7\"");
}

#[cgp_fn]
#[handle_error]
pub fn raise_then_wrap(&self, succeed: bool) -> Result<u32, Error> {
    find(succeed).raise_error::<Failure>().wrap_error("outer")
}

#[cgp_fn]
#[handle_error]
pub fn raise_map_wrap(&self, succeed: bool) -> Result<u32, Error> {
    find(succeed)
        .raise_error::<Failure>()
        .map(|value| value + 1)
        .wrap_error("outer")
}

#[cgp_fn]
#[handle_error]
pub fn method_after_question_mark(&self, succeed: bool) -> Result<Option<u32>, Error> {
    Ok(find(succeed).raise_error::<Failure>()?.checked_add(1))
}

#[cgp_fn]
#[handle_error]
pub fn nested_in_an_argument(&self, first: bool, second: bool) -> Result<u32, Error> {
    find(first)
        .raise_error::<Failure>()
        .or_else(|_| find(second).raise_and_wrap_error::<Failure>("second"))
}

// Property: for all chains of several magic methods, with an ordinary method, a `?`, or a closure
//   between them, each call receives what the one before it gives.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn several_magic_methods_run_in_the_order_of_the_chain() {
    assert_eq!(App.raise_then_wrap(true), Ok(1));
    assert_eq!(App.raise_then_wrap(false), Err("outer: failure".to_owned()));
    assert_eq!(App.raise_map_wrap(true), Ok(2));
    assert_eq!(App.raise_map_wrap(false), Err("outer: failure".to_owned()));
    assert_eq!(App.method_after_question_mark(true), Ok(Some(2)));
    assert_eq!(
        App.method_after_question_mark(false),
        Err("failure".to_owned())
    );
    assert_eq!(App.nested_in_an_argument(true, false), Ok(1));
    assert_eq!(App.nested_in_an_argument(false, true), Ok(1));
    assert_eq!(
        App.nested_in_an_argument(false, false),
        Err("second: failure".to_owned())
    );
}

/// Which positions saw a chain that succeeds, one character for each.
#[cgp_fn]
#[handle_error]
pub fn positions(&self, succeed: bool) -> String {
    let mut seen = String::new();

    find(succeed).raise_error::<Failure>().ok();

    if find(succeed).raise_error::<Failure>().is_ok() {
        seen.push('c');
    }
    if !find(succeed).raise_error::<Failure>().is_err() {
        seen.push('n');
    }
    match find(succeed).raise_error::<Failure>().ok() {
        Some(_) => seen.push('s'),
        None => seen.push('-'),
    }
    let mut again = succeed;
    while find(again).raise_error::<Failure>().is_ok() {
        seen.push('w');
        again = false;
    }
    seen
}

// Property: for all positions where a `match` could end a statement or an operand early, the
//   chain is one expression.
// Concern: a magic method becomes a `match`, and a statement that starts with a `match` ends at
//   its closing brace, so `match … {}.ok();` could be read as two statements.
// Handled: Rust reads a `.` after a `match` that starts a statement as a method call on it.
#[test]
fn chain_is_one_expression_in_each_position() {
    assert_eq!(App.positions(true), "cnsw");
    assert_eq!(App.positions(false), "-");
}

pub struct Text(String);

impl Text {
    fn head(&self) -> Result<&str, Failure> {
        self.0.get(..2).ok_or(Failure)
    }
}

#[cgp_fn]
#[handle_error]
pub fn head_length(&self, text: &str) -> usize {
    Text(text.to_owned())
        .head()
        .raise_error::<Failure>()
        .map_or(0, str::len)
}

// Property: for all chains whose value borrows from a temporary, the temporary lives until the end
//   of the statement, as in a plain chain.
// Concern: the call that makes the temporary moves into the head of a `match`.
// Handled: Rust drops a temporary of the head at the end of the whole statement.
#[test]
fn chain_may_borrow_from_a_temporary() {
    assert_eq!(App.head_length("text"), 2);
    assert_eq!(App.head_length("t"), 0);
}

#[cgp_fn]
#[handle_error]
pub fn counted_chain(&self, runs: &Cell<u32>) -> Result<u32, Error> {
    let load = || {
        runs.set(runs.get() + 1);
        find(false)
    };
    load()
        .raise_error::<Failure>()
        .wrap_error("first")
        .wrap_error("second")
}

// Property: for all chains, the first receiver runs once.
// Concern: each magic method puts the calls before it into its own expansion, so a receiver that
//   stood in both arms would run once for each method.
// Handled: the receiver stands in the head of the `match` alone.
#[test]
fn receiver_of_a_chain_runs_once() {
    let runs = Cell::new(0);
    assert_eq!(
        App.counted_chain(&runs),
        Err("second: first: failure".to_owned())
    );
    assert_eq!(runs.get(), 1);
}

#[cgp_fn]
#[async_trait]
#[handle_error]
pub async fn after_await(&self, succeed: bool) -> Option<u32> {
    async { find(succeed) }.await.raise_error::<Failure>().ok()
}

// Property: a chain works after an `.await`, which then stands in the head of the `match`.
#[test]
fn chain_works_after_an_await() {
    assert_eq!(futures::executor::block_on(App.after_await(true)), Some(1));
    assert_eq!(futures::executor::block_on(App.after_await(false)), None);
}
