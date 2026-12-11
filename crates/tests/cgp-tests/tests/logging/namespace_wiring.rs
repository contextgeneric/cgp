//! A context that joins `DefaultNamespace` wires its logging by path, in three forms: each role by
//! its own path, the logger forwarded whole beside a filter wired per level, and one aggregate
//! provider for all of `@cgp.core.log`. Each form records calls with and without a receiver, and
//! the per-level form drops a level whose filter is wired to `IgnoreLog`.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md.

use std::sync::Mutex;

use cgp::core::log::{IgnoreLog, LevelInfo, LevelTrace, LevelWarn};
use cgp::core::log_extra::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, LogValue,
    NoCommonLogFields,
};
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded, take_recorded_without_context};

#[cgp_impl(new RequestIdFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] request_id: &u64,
        f: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        f(&[request_id])
    }
}

/// Logs at TRACE, INFO, and WARN with a receiver.
#[cgp_fn]
#[handle_log]
pub fn note(&self, step: u64) {
    log_trace!(step = step; "trace");
    log_info!(step = step; "info");
    log_warn!(step = step; "warn");
}

/// Logs at INFO without a receiver.
#[cgp_fn]
#[handle_log]
pub fn boot() {
    log_info!("boot");
}

/// A context whose roles are each wired by their own path.
#[derive(HasField)]
pub struct RolesApp {
    pub request_id: u64,
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    RolesApp {
        namespace DefaultNamespace;

        @cgp.core.log.logger: Record,
        @cgp.core.log.filter: EnableLog,
        @cgp.core.log.fields: RequestIdFields,
    }
}

/// A context that forwards the logger whole and wires the filter per level, TRACE to `IgnoreLog`.
#[derive(HasField)]
pub struct NoTraceApp {
    pub request_id: u64,
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    NoTraceApp {
        namespace DefaultNamespace;

        @cgp.core.log.logger: Record,
        @cgp.core.log.filter.LogFilterComponent.LevelTrace: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn]: EnableLog,
        @cgp.core.log.fields: RequestIdFields,
    }
}

// An aggregate provider for all of `@cgp.core.log`, keyed by paths, so it joins the namespace
// itself.
delegate_components! {
    new RecordAllLog {
        namespace DefaultNamespace;

        @cgp.core.log.logger: Record,
        @cgp.core.log.filter: EnableLog,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}

/// A context that wires all of `@cgp.core.log` to one aggregate provider.
#[derive(HasField)]
pub struct BundleApp {
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    BundleApp {
        namespace DefaultNamespace;

        @cgp.core.log: RecordAllLog,
    }
}

/// The level and fields of each call recorded into `calls`.
fn levels_and_fields(calls: &Mutex<Vec<Recorded>>) -> Vec<(String, Vec<String>)> {
    take_recorded(calls)
        .into_iter()
        .map(|recorded| (recorded.level, recorded.fields))
        .collect()
}

/// The record of one call at `level`, with `common` ahead of the `step` field.
fn call(level: &str, common: &[&str], step: u64) -> (String, Vec<String>) {
    let mut fields: Vec<String> = common.iter().map(|field| field.to_string()).collect();
    fields.push(format!("step=u64:{step}"));
    (level.to_owned(), fields)
}

// Property: for a context that joins `DefaultNamespace` and wires `@cgp.core.log.logger`,
//   `.filter`, and `.fields` each to a provider, every call reaches the logger its receiver picks,
//   with the context's common fields on a call with a receiver.
// Relies on: the loggers are registered under `@cgp.core.log.logger`, the filter under `.filter`,
//   and the common fields under `.fields`; `Record` serves both loggers.
// Reaches: `EnableLog` admits every level, so each call of `note` records into the context and the
//   call of `boot` into the thread-local.
#[test]
fn roles_wired_by_path_record_both_kinds_of_call() {
    let app = RolesApp {
        request_id: 7,
        recorded_calls: Mutex::default(),
    };
    app.note(1);
    RolesApp::boot();

    let common = ["request_id=u64:7"];
    assert_eq!(
        levels_and_fields(&app.recorded_calls),
        [
            call("LevelTrace", &common, 1),
            call("LevelInfo", &common, 1),
            call("LevelWarn", &common, 1),
        ]
    );
    let boot = take_recorded_without_context();
    assert_eq!(boot.len(), 1, "`boot` records without a context");
    assert_eq!(boot[0].message, "boot");
}

// Property: a context whose filter for a level is wired to `IgnoreLog` by
//   `@cgp.core.log.filter.LogFilterComponent.<Level>` records nothing at that level, while the
//   logger forwarded whole by `@cgp.core.log.logger` records the other levels.
// Relies on: the magic macros call the logger only inside the filter's `if`; `IgnoreLog`'s filter
//   answers `false`.
// Reaches: the bracket group wires INFO and WARN to `EnableLog`, so those calls reach `Record`,
//   and the TRACE entry, beside the whole-path logger, does not overlap it.
#[test]
fn a_filter_wired_per_level_drops_trace_beside_a_whole_path_logger() {
    let app = NoTraceApp {
        request_id: 9,
        recorded_calls: Mutex::default(),
    };
    app.note(2);

    let common = ["request_id=u64:9"];
    assert_eq!(
        levels_and_fields(&app.recorded_calls),
        [call("LevelInfo", &common, 2), call("LevelWarn", &common, 2)]
    );
}

// Property: a context that wires `@cgp.core.log` to an aggregate provider that joins
//   `DefaultNamespace` reaches every logging component through it.
// Relies on: the lookup reaches the aggregate provider keyed by the component's own path, which
//   the aggregate's own `namespace` line routes to its path entries.
// Reaches: `RecordAllLog` wires `EnableLog` and `NoCommonLogFields`, so each call records, without
//   common fields.
#[test]
fn an_aggregate_provider_serves_the_whole_namespace_path() {
    let app = BundleApp {
        recorded_calls: Mutex::default(),
    };
    app.note(3);
    BundleApp::boot();

    assert_eq!(
        levels_and_fields(&app.recorded_calls),
        [
            call("LevelTrace", &[], 3),
            call("LevelInfo", &[], 3),
            call("LevelWarn", &[], 3),
        ]
    );
    assert_eq!(take_recorded_without_context().len(), 1);
}
