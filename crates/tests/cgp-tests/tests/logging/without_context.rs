//! A context whose logger implements only `Logger` serves a call with a receiver through
//! `LogWithoutContext`, which forwards the call to the context's own `CanLog`.
//!
//! See cgp-knowledge-base/cgp/reference/providers/log_providers.md.

use std::sync::Mutex;

use cgp::core::log::{LogWithoutContext, LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{EnableLog, LogFilterComponent};
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded_without_context};

#[cgp_fn]
#[handle_log]
fn serve(&self, port: u16) {
    log_info!(port = port; "serving");
}

#[derive(Default, HasField)]
pub struct App {
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    App {
        LoggerComponent: Record,
        LoggerWithContextComponent: LogWithoutContext,
        LogFilterComponent: EnableLog,
    }
}

// Property: for all calls with a receiver from a context wired to `LogWithoutContext`, the
//   context's `CanLog` receives the call's level and event unchanged.
// Relies on: `Record`'s `log`, which records the level, the message, the site, and each typed
//   field into the thread-local.
// Reaches: `serve` has a receiver, so its call goes to `CanLogWithContext`, whose only provider
//   here is `LogWithoutContext`; the filter admits every call, and a record in the thread-local can
//   come only through `log`.
#[test]
fn a_call_with_a_receiver_reaches_the_contexts_logger_without_it() {
    let app = App::default();
    app.serve(8080);

    let recorded = take_recorded_without_context();
    assert_eq!(recorded.len(), 1, "the one call reaches `CanLog`");
    assert_eq!(recorded[0].level, "LevelInfo");
    assert_eq!(recorded[0].message, "serving");
    assert_eq!(recorded[0].fields, ["port=u64:8080"]);
    assert_eq!(recorded[0].file, file!(), "the call's site stays its own");
}
