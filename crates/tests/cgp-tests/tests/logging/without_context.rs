//! A context whose logger implements only `Logger` serves a call with a receiver through
//! `LogWithoutContext`, which forwards the call to the context's own `CanLog`.
//!
//! See cgp-knowledge-base/cgp/reference/providers/log_providers.md.

use cgp::core::log::{LogWithoutContext, LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{EnableLog, LogFilterComponent};
use cgp::prelude::*;

use super::recording::{Record, take_recorded_without_context};

/// Logs one INFO call and returns the line it is written on.
#[cgp_fn]
#[handle_log]
fn serve(&self, port: u16) -> u32 {
    // The log call sits on the line after this one.
    let line = line!() + 1;
    log_info!(port = port; "serving");
    line
}

pub struct App;

delegate_components! {
    App {
        LoggerComponent: Record,
        LoggerWithContextComponent: LogWithoutContext,
        LogFilterComponent: EnableLog,
    }
}

// Property: for all calls with a receiver from a context wired to `LogWithoutContext`, the
//   context's `CanLog` receives the call's level and event unchanged.
// Relies on: `Record`'s `log`, which records the level, the message, each part of the site, and
//   each typed field into the thread-local.
// Reaches: `serve` has a receiver, so its call goes to `CanLogWithContext`, whose only provider
//   here is `LogWithoutContext`; the filter admits every call, and a record in the thread-local can
//   come only through `log`.
#[test]
fn log_without_context_passes_a_call_with_a_receiver_to_can_log_unchanged() {
    let line = App.serve(8080);

    let recorded = take_recorded_without_context();
    assert_eq!(recorded.len(), 1, "the one call reaches `CanLog`");
    let call = &recorded[0];
    assert_eq!(call.level, "LevelInfo");
    assert_eq!(call.message, "serving");
    assert_eq!(call.fields, ["port=u64:8080"]);
    assert_eq!(
        (call.target, call.module_path, call.file, call.line),
        (module_path!(), module_path!(), file!(), line),
        "the call's site stays its own, with the module path as its target"
    );
}
