//! Each magic method in a `#[cgp_fn]` function raises or wraps the error that its expansion,
//! written by hand, would: with a receiver, every call goes through `CanRaiseErrorWithContext` or
//! `CanWrapErrorWithContext`, whose providers read the context, and without one through
//! `CanRaiseError` or `CanWrapError`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent, ErrorWrapperWithContext,
    ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
}

/// A source error that does not implement `Display`, so only its raiser formats it.
#[derive(Debug)]
pub struct Failure(pub &'static str);

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

#[cgp_impl(FormatMessage)]
impl ErrorRaiser<Failure> for App {
    fn raise_error(failure: Failure) -> String {
        format!("failure: {}", failure.0)
    }
}

#[cgp_impl(new WrapMessage)]
impl<'a> ErrorWrapper<FormattedArguments<'a>> for App {
    fn wrap_error(error: String, detail: FormattedArguments<'a>) -> String {
        format!("{}: {error}", detail.arguments)
    }
}

/// Raises through the context's plain raiser, then prefixes the context's name, so a test sees
/// that a call with a receiver reached the context.
#[cgp_impl(new RaiseWithName)]
#[uses(CanRaiseError<Source>)]
impl<Source> ErrorRaiserWithContext<Source> for App {
    fn raise_error_with_context(&self, source: Source) -> String {
        format!(
            "[{}] {}",
            self.name,
            <App as CanRaiseError<Source>>::raise_error(source)
        )
    }
}

/// Wraps through the context's plain wrapper, then prefixes the context's name.
#[cgp_impl(new WrapWithName)]
#[uses(CanWrapError<Detail>)]
impl<Detail> ErrorWrapperWithContext<Detail> for App {
    fn wrap_error_with_context(&self, error: String, detail: Detail) -> String {
        format!(
            "[{}] {}",
            self.name,
            <App as CanWrapError<Detail>>::wrap_error(error, detail)
        )
    }
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorWrapperComponent: WrapMessage,
        ErrorRaiserWithContextComponent: RaiseWithName,
        ErrorWrapperWithContextComponent: WrapWithName,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: FormatMessage,
        @ErrorRaiserComponent.Failure: FormatMessage,
    }
}

fn find(key: &str) -> Result<u32, Failure> {
    if key == "present" {
        Ok(1)
    } else {
        Err(Failure("missing"))
    }
}

#[cgp_fn]
#[handle_error]
pub fn check_code(&self, code: u32) -> Result<u32, Error> {
    if code == 0 {
        Ok(code)
    } else {
        Err(raise_error!("code {code}"))
    }
}

#[cgp_fn]
#[handle_error]
pub fn lookup(&self, key: &str) -> Result<u32, Error> {
    find(key).raise_error::<Failure>()
}

#[cgp_fn]
#[handle_error(Failure)]
pub fn lookup_untyped(&self, key: &str) -> Result<u32, Error> {
    find(key).raise_error()
}

#[cgp_fn]
#[uses(CheckCode)]
#[handle_error]
pub fn check_twice(&self, code: u32) -> Result<u32, Error> {
    self.check_code(code).wrap_error("checking {code} twice")
}

#[cgp_fn]
#[handle_error]
pub fn lookup_in_detail(&self, key: &str) -> Result<u32, Error> {
    find(key).raise_and_wrap_error::<Failure>("looking up {key}")
}

#[cgp_fn]
#[handle_error]
pub fn parse_level(level: u32) -> Result<u32, Error> {
    if level <= 3 {
        Ok(level)
    } else {
        Err(raise_error!("level {level} is above 3"))
    }
}

#[cgp_fn]
#[handle_error]
pub fn code_error(&self, code: u32) -> Error {
    raise_error!("code {code}")
}

#[cgp_fn]
#[uses(ParseLevel)]
#[handle_error]
pub fn parse_first_level(level: u32) -> Result<u32, Error> {
    Self::parse_level(level).wrap_error("first level")
}

#[cgp_fn]
#[handle_error]
pub fn find_without_context(key: &str) -> Result<u32, Error> {
    find(key).raise_error::<Failure>()
}

#[cgp_fn]
#[handle_error]
pub fn lookup_without_context(key: &str) -> Result<u32, Error> {
    find(key).raise_and_wrap_error::<Failure>("looking up {key}")
}

// One function per receiver form beside `&self`, each raising through the context.

#[cgp_fn]
#[handle_error]
pub fn check_code_mut(&mut self, code: u32) -> Result<u32, Error> {
    Err(raise_error!("mutable code {code}"))
}

#[cgp_fn]
#[handle_error]
pub fn check_code_owned(self, code: u32) -> Result<u32, Error> {
    Err(raise_error!("owned code {code}"))
}

#[cgp_fn]
#[handle_error]
pub fn check_code_boxed(self: Box<Self>, code: u32) -> Result<u32, Error> {
    Err(raise_error!("boxed code {code}"))
}

#[cgp_fn]
#[handle_error]
pub fn check_code_borrowed<'a>(&'a self, code: u32) -> Result<u32, Error> {
    Err(raise_error!("borrowed code {code}"))
}

#[cgp_fn]
#[handle_error]
pub fn check_named_argument(&self, code: u32) -> Result<u32, Error> {
    Err(raise_error!("code {c:03}", c = code))
}

#[cgp_fn]
#[handle_error]
pub fn check_name<Name: core::fmt::Display>(&self, name: Name) -> Result<(), Error> {
    Err(raise_error!("bad name {name}"))
}

fn app() -> App {
    App {
        name: "app".to_owned(),
    }
}

// Property: for `raise_error!` with a receiver, the error is
// `self.raise_error_with_context(FormattedArguments::new(format_args!(…)))`, and the `Ok` path is
// untouched.
// Relies on: the desugaring's unit tests; `RaiseWithName` prints the context's name before the
// plain raiser's text.
#[test]
fn raise_error_macro_raises_the_message_with_its_context() {
    assert_eq!(app().check_code(0), Ok(0));
    assert_eq!(app().check_code(7), Err("[app] code 7".to_owned()));
    // At a body's tail, `raise_error!` is a statement macro.
    assert_eq!(app().code_error(7), "[app] code 7");
}

// Property: for `.raise_error::<E>()` and for `.raise_error()` with `E` listed in
// `#[handle_error(E)]`, the error is raised as `E` through the context, and the value passes
// through.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
// Reaches: `"absent"` makes `find` fail, so the `Err` arm runs.
#[test]
fn raise_error_raises_the_source_error() {
    assert_eq!(app().lookup("present"), Ok(1));
    assert_eq!(
        app().lookup("absent"),
        Err("[app] failure: missing".to_owned())
    );
    assert_eq!(
        app().lookup_untyped("absent"),
        Err("[app] failure: missing".to_owned())
    );
}

// Property: for `.wrap_error`, the abstract error is wrapped with the message, not raised again.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
// Reaches: a nonzero code makes `check_code` fail, so the `Err` arm runs.
#[test]
fn wrap_error_wraps_the_abstract_error() {
    assert_eq!(app().check_twice(0), Ok(0));
    assert_eq!(
        app().check_twice(7),
        Err("[app] checking 7 twice: [app] code 7".to_owned()),
    );
}

// Property: for `.raise_and_wrap_error::<E>`, the error is raised as `E`, then wrapped, both
// through the context.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
// Reaches: `"absent"` makes `find` fail, so the `Err` arm runs.
#[test]
fn raise_and_wrap_error_raises_then_wraps() {
    assert_eq!(app().lookup_in_detail("present"), Ok(1));
    assert_eq!(
        app().lookup_in_detail("absent"),
        Err("[app] looking up absent: [app] failure: missing".to_owned()),
    );
}

// Property: for every receiver form, the call borrows the context through `Borrow<Self>`.
// Concern: a `&'a self` receiver declares `'a` on the impl, which a `for<'a>` binder on the message
// bound would shadow (`E0496`).
// Handled: the message bounds use the binder `for<'__message>`.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn every_receiver_form_lends_its_context() {
    assert_eq!(
        app().check_code_mut(7),
        Err("[app] mutable code 7".to_owned())
    );
    assert_eq!(
        app().check_code_owned(7),
        Err("[app] owned code 7".to_owned())
    );
    assert_eq!(
        Box::new(app()).check_code_boxed(7),
        Err("[app] boxed code 7".to_owned()),
    );
    assert_eq!(
        app().check_code_borrowed(7),
        Err("[app] borrowed code 7".to_owned())
    );
}

// Property: in a function generic over a type, the generic parameter moves to the trait and the
// impl, and the message bounds name only `Self`.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn generic_functions_raise_messages() {
    assert_eq!(app().check_name("x"), Err("[app] bad name x".to_owned()));
}

// Property: for a message with a named argument, the visitor parses the message as
// expressions, so `c = code` is an assignment expression that it must print back unchanged for
// `format_args!` to read it as a named argument.
// Concern: re-emitting the parsed message could change how `format_args!` reads it.
// Handled: the visitor re-emits the message from its parsed expressions, and `c = code` prints
// back as the same tokens, which `format_args!` reads as a named argument.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn named_arguments_reach_format_args() {
    assert_eq!(
        app().check_named_argument(7),
        Err("[app] code 007".to_owned())
    );
}

// Property: without a receiver, each call goes through `CanRaiseError` or `CanWrapError`, whose
// providers here carry no context.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn messages_without_a_receiver_carry_no_context() {
    assert_eq!(App::parse_level(2), Ok(2));
    assert_eq!(App::parse_level(5), Err("level 5 is above 3".to_owned()));
    assert_eq!(
        App::parse_first_level(5),
        Err("first level: level 5 is above 3".to_owned()),
    );
    assert_eq!(
        App::find_without_context("absent"),
        Err("failure: missing".to_owned())
    );
    assert_eq!(
        App::lookup_without_context("absent"),
        Err("looking up absent: failure: missing".to_owned()),
    );
}
