//! What the rewrite keeps as written, and what it rewrites inside closures, `async` blocks, and
//! macro bodies.

use cgp_macro_core::visitors::QualifiedSelf;
use quote::quote;

use super::{block_text, desugar};

// Property: the first postcondition of `desugar_log_handlers`: a nested item keeps its magic
// macros, since its `Self` and `self` are its own.
// Concern: a magic macro rewritten inside a nested `fn` would name the outer `Self` and `self`,
// which fails with `E0401` and `E0434`, as an earlier draft of `#[handle_error]`'s visitor did.
// Handled: the visitor's `visit_item_mut` does nothing, so it never enters a nested item.
#[test]
fn nested_item_keeps_its_magic_macros() {
    let body = quote!({
        fn helper() {
            log_info!("nested");
        }
        log_warn!("outer");
    });

    let (actual, bounds) = desugar(&QualifiedSelf::SelfType, "&self", body);

    assert!(
        actual.contains("log_info ! (\"nested\")"),
        "the nested item's `log_info!` stays as written: {actual}",
    );
    assert!(
        !actual.contains("log_warn !"),
        "the outer `log_warn!` is rewritten: {actual}",
    );
    assert_eq!(
        bounds.len(),
        2,
        "only the outer call adds bounds: {bounds:?}"
    );
}

// Property: the first postcondition of `desugar_log_handlers`: a macro named by a path, such as
// `log::info!` or `crate::log_info!`, and a macro without a magic name are not magic macros and
// stay as written.
#[test]
fn path_macros_stay_as_written() {
    let body = quote!({
        log::info!("from the log crate");
        crate::log_info!("user macro");
        println!("{}", log_info);
    });

    let (actual, bounds) = desugar(&QualifiedSelf::SelfType, "&self", body.clone());

    assert_eq!(actual, block_text(body));
    assert!(
        bounds.is_empty(),
        "no bound for macros left alone: {bounds:?}"
    );
}

// Property: the first postcondition of `desugar_log_handlers`: closures and `async` blocks share
// the function's `Self` and `self`, so their magic macros are rewritten.
#[test]
fn closures_and_async_blocks_are_rewritten() {
    let (actual, _) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({
            let f = || log_info!("in a closure");
            let g = async { log_info!("in an async block") };
        }),
    );

    assert!(
        !actual.contains("log_info !"),
        "both calls are rewritten: {actual}",
    );
}

// Property: the first postcondition of `desugar_log_handlers`: a macro body that holds a magic
// macro and parses as expressions is rewritten; one that does not parse is rejected with a spanned
// message, and one without a magic macro is left as written.
// Reaches: `vec![log_info; 2]` names a magic macro without a `!`, and `vec![crate::log_info!(…); 2]`
// names one by a path, each in a body that does not parse, where a false match would be rejected
// rather than re-emitted unchanged.
#[test]
fn macro_bodies_are_rewritten_only_when_they_hold_a_magic_macro() {
    let untouched = quote!({
        let names = vec![log_info; 2];
        let calls = vec![crate::log_info!("user macro"); 2];
    });
    let (actual, _) = desugar(&QualifiedSelf::SelfType, "&self", untouched.clone());
    assert_eq!(actual, block_text(untouched));

    let (actual, bounds) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({ vec![log_info!("in a vec")] }),
    );
    assert!(
        actual.starts_with("{ vec ! [{ static __CGP_LOG_SITE"),
        "the magic macro inside `vec!` is rewritten: {actual}",
    );
    assert_eq!(
        bounds.len(),
        2,
        "the rewritten call adds its bounds: {bounds:?}"
    );
}
