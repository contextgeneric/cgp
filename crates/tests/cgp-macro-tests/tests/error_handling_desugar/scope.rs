//! What the rewrite keeps as written, and what it rewrites inside macro bodies and closures.

use cgp_macro_core::visitors::QualifiedSelf;
use quote::quote;

use super::{block_text, desugar};

// Property: the first postcondition of `desugar_error_handlers`: a nested item keeps its magic
// methods, since its `Self` and `self` are its own.
// Concern: an earlier draft of the visitor rewrote `raise_error!` inside a nested `fn`, whose
// expansion then named the outer `Self` and `self` and failed with `E0401` and `E0434`.
// Handled: the visitor's `visit_item_mut` does nothing, so it never enters a nested item.
#[test]
fn nested_item_keeps_its_magic_methods() {
    let body = quote!({
        fn helper(code: u32) -> Error {
            raise_error!("nested: {}", code)
        }
        load().wrap_error("outer")
    });

    let (actual, _) = desugar(&QualifiedSelf::SelfType, "&self", body);

    assert!(
        actual.contains("raise_error ! (\"nested: {}\" , code)"),
        "the nested item's `raise_error!` stays as written: {actual}",
    );
    assert!(
        !actual.contains(". wrap_error"),
        "the outer `.wrap_error` is rewritten: {actual}",
    );
}

// Property: the first postcondition of `desugar_error_handlers`: a call through a path, and a
// `raise_error!` named by a path, are not magic methods and stay as written.
#[test]
fn path_calls_stay_as_written() {
    let body = quote!({
        Wrapper::wrap_error(&w, "detail");
        crate::raise_error!("user macro")
    });

    let (actual, bounds) = desugar(&QualifiedSelf::SelfType, "&self", body.clone());

    assert_eq!(actual, block_text(body));
    assert!(
        bounds.is_empty(),
        "no bound for calls left alone: {bounds:?}"
    );
}

// Property: the first postcondition of `desugar_error_handlers`: a macro body that parses as
// expressions is rewritten, and one without a magic method is left as written.
// Reaches: the untouched bodies hold the names a magic method uses, in no position the scan for
// magic names accepts: a plain identifier, and `raise_error!` after `::`, each in a body that does
// not parse, where a false match would be rejected rather than re-emitted unchanged.
// Concern: an earlier draft of the visitor did not rewrite inside a macro call, so
// `vec![r.raise_error()]` kept a call to a method that does not exist and failed with `E0599`.
// Handled: `visit_macro_mut` parses a body that holds a magic name as comma-separated expressions
// and rewrites each one.
#[test]
fn macro_bodies_are_rewritten_only_when_they_hold_a_magic_method() {
    // `wrap_error` as a plain name and a path-qualified `raise_error!` are not magic names; inside
    // a body that does not parse, such as `vec![x; n]`, a false match would be rejected.
    let untouched = quote!({
        println!("{}", value);
        let names = vec![wrap_error; 2];
        let messages = vec![crate::raise_error!("user macro"); 2];
        matches!(value, Some(_) | None)
    });
    let (actual, _) = desugar(&QualifiedSelf::SelfType, "&self", untouched.clone());
    assert_eq!(actual, block_text(untouched));

    let (actual, bounds) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({ vec![load().raise_error::<A>()] }),
    );
    assert!(
        actual.starts_with("{ vec ! [match load ()"),
        "the magic method inside `vec!` is rewritten: {actual}",
    );
    assert_eq!(
        bounds.len(),
        1,
        "the rewritten call adds its bound: {bounds:?}"
    );
}

// Property: the first postcondition of `desugar_error_handlers`: a closure shares the function's
// `Self` and `self`, so its magic methods are rewritten.
#[test]
fn closures_are_rewritten() {
    let (actual, _) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({ items.iter().map(|item| item.parse().raise_error::<A>()) }),
    );

    assert!(
        !actual.contains(". raise_error"),
        "the closure's `.raise_error` is rewritten: {actual}",
    );
}

// Property: the first postcondition of `desugar_error_handlers`: a struct-literal receiver, which a
// `match` scrutinee cannot hold bare, is rewritten into a `match` that still parses.
// Concern: `match Outcome { … } { … }` would read the struct literal's braces as the `match` body.
// Handled: `error_arm_match` sets the receiver on the parsed `ExprMatch`, whose printing
// parenthesizes a struct literal.
#[test]
fn struct_literal_receiver_is_parenthesized() {
    let (actual, _) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({ Outcome { code: 1 }.into_result().raise_error::<A>() }),
    );

    assert!(
        actual.starts_with("{ match (Outcome { code : 1 }) . into_result () {"),
        "the struct literal is parenthesized: {actual}",
    );
}
