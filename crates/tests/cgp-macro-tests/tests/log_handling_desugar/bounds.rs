//! The bounds `desugar_log_handlers` returns: one filter and one logger bound per level used, in
//! the order of the calls, each once.

use cgp_macro_core::visitors::QualifiedSelf;
use quote::quote;

use super::{desugar, filter_bound, logger_bound};

// Property: the second postcondition of `desugar_log_handlers`: the bounds follow the calls'
// order, the filter bound before the logger bound, and a level used twice adds its bounds once.
#[test]
fn bounds_follow_the_calls_once_per_level() {
    let (_, bounds) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({
            log_warn!("first");
            log_info!("second");
            log_warn!(k = 1; "third");
        }),
    );

    let warn = quote!(::cgp::macro_prelude::LevelWarn);
    let info = quote!(::cgp::macro_prelude::LevelInfo);
    assert_eq!(
        bounds,
        vec![
            filter_bound(warn.clone()),
            logger_bound(warn, true),
            filter_bound(info.clone()),
            logger_bound(info, true),
        ],
    );
}

// Property: the first and second postconditions of `desugar_log_handlers`: a magic macro inside
// another's field is rewritten, and its bounds come before the outer call's.
// Concern: the outer call's arguments could keep the inner macro as written, or the inner call's
// bounds could be lost when the outer block replaces the expression.
// Handled: `desugar_macro` visits the parsed level, fields, and message before it builds the
// outer block.
#[test]
fn inner_calls_are_rewritten_and_their_bounds_come_first() {
    let (actual, bounds) = desugar(
        &QualifiedSelf::SelfType,
        "&self",
        quote!({
            log_info!(n = { log_debug!("inner"); 1 }; "outer");
        }),
    );

    assert!(
        !actual.contains("log_debug !"),
        "the inner macro is rewritten: {actual}"
    );
    let debug = quote!(::cgp::macro_prelude::LevelDebug);
    let info = quote!(::cgp::macro_prelude::LevelInfo);
    assert_eq!(
        bounds,
        vec![
            filter_bound(debug.clone()),
            logger_bound(debug, true),
            filter_bound(info.clone()),
            logger_bound(info, true),
        ],
    );
}
