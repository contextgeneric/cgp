//! A context whose filter for a level is wired to `IgnoreLog` skips every call at that level before
//! the call evaluates its fields, while a level wired to a recording provider records.
//!
//! See cgp-knowledge-base/cgp/reference/providers/log_providers.md, and
//! cgp-knowledge-base/cgp/reference/components/can_log.md for the law between the two components.

use core::cell::{Cell, RefCell};
use core::fmt::Debug;

use cgp::core::log::{
    EnableLog, IgnoreLog, LevelDebug, LevelInfo, LogFields, LogFilterComponent, LogSite, Logger,
    LoggerComponent,
};
use cgp::prelude::*;

std::thread_local! {
    static RECORDED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

#[cgp_new_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEvent<'a>> for RecordLevel {
    fn log(level: Level, event: LogEvent<'a>) {
        RECORDED.with(|recorded| {
            recorded
                .borrow_mut()
                .push(format!("{level:?}: {}", event.message))
        });
    }
}

pub struct App;

delegate_components! {
    App {
        open { LoggerComponent, LogFilterComponent };

        @LogFilterComponent.LevelDebug: IgnoreLog,
        @LoggerComponent.<Detail> LevelDebug.Detail: IgnoreLog,
        @LogFilterComponent.LevelInfo: EnableLog,
        @LoggerComponent.<Detail> LevelInfo.Detail: RecordLevel,
    }
}

/// A log call at `level` in the shape a log call takes: the field expression, which counts its
/// evaluations, and the message run only inside the filter's `if`.
fn log_call<Context, Level>(level: Level, evaluations: &Cell<u32>)
where
    Context: CanFilterLog<Level> + for<'a> CanLog<Level, LogEvent<'a>>,
{
    static SITE: LogSite = LogSite::new("logging::level_removal", module_path!(), file!(), line!());
    const KEYS: [&str; 1] = ["count"];

    if Context::log_enabled(&level, &SITE, &KEYS) {
        let count = {
            evaluations.set(evaluations.get() + 1);
            evaluations.get()
        };
        Context::log(
            level,
            LogEvent {
                site: &SITE,
                message: format_args!("called"),
                fields: LogFields::new(&KEYS, &[&count]),
            },
        );
    }
}

fn recorded() -> Vec<String> {
    RECORDED.with(|recorded| recorded.borrow().clone())
}

// Property: for all contexts whose filter for a level is wired to `IgnoreLog`, a call at that
//   level evaluates none of its field expressions and does not reach a provider.
// Relies on: `IgnoreLog`'s filter returns false, by reading; `log_call` evaluates its field and
//   calls `log` only inside the filter's `if`, as a log call does.
// Reaches: `App` wires DEBUG's filter to `IgnoreLog` and INFO's to `EnableLog` with a recording
//   logger, so the INFO call, written the same way, shows that the DEBUG call stops at its filter.
#[test]
fn ignored_level_evaluates_no_field_and_records_nothing() {
    let evaluations = Cell::new(0);

    log_call::<App, _>(LevelDebug, &evaluations);
    assert_eq!(evaluations.get(), 0, "an ignored level evaluates no field");
    assert!(recorded().is_empty(), "an ignored level records nothing");

    log_call::<App, _>(LevelInfo, &evaluations);
    assert_eq!(
        evaluations.get(),
        1,
        "an enabled level evaluates its field once"
    );
    assert_eq!(
        recorded(),
        ["LevelInfo: called"],
        "an enabled level records its call"
    );
}
