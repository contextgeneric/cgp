//! The recording logger the logging tests wire: it writes each call's level, detail kind, site,
//! message, and fields, each field as its key, its `LogPrimitive` variant, and its text, so a test
//! sees whether a value stayed typed. A call with a receiver records into the calling context's
//! `recorded_calls` field, which the logger reads through `HasRecordedCalls`; a call without a
//! receiver passes a `LogEvent`, which lacks a context, so it records into a thread-local.

use core::cell::RefCell;
use core::fmt::Debug;
use std::sync::Mutex;

use cgp::core::log::{LogFields, LogPrimitive, LogValue, Logger, LoggerComponent};
use cgp::prelude::*;

std::thread_local! {
    static CALLS_WITHOUT_CONTEXT: RefCell<Vec<Recorded>> = const { RefCell::new(Vec::new()) };
}

/// The calls a context recorded, in a `Mutex` so a context stays `Sync` and an `async` call that
/// borrows it stays `Send`.
#[cgp_auto_getter]
pub trait HasRecordedCalls {
    fn recorded_calls(&self) -> &Mutex<Vec<Recorded>>;
}

/// One recorded call.
#[derive(Clone, Debug, PartialEq)]
pub struct Recorded {
    pub level: String,
    pub with_context: bool,
    pub target: &'static str,
    pub module_path: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub message: String,
    pub fields: Vec<String>,
}

/// The calls recorded into `calls` so far, which the call removes.
pub fn take_recorded(calls: &Mutex<Vec<Recorded>>) -> Vec<Recorded> {
    core::mem::take(&mut *calls.lock().unwrap())
}

/// The calls without a receiver recorded on this thread so far, which the call removes.
pub fn take_recorded_without_context() -> Vec<Recorded> {
    CALLS_WITHOUT_CONTEXT.with(|calls| calls.take())
}

/// Each field as `key=variant:text`, the context's common fields first.
fn field_texts(common: &[(&str, &dyn LogValue)], fields: &LogFields<'_>) -> Vec<String> {
    let call = fields
        .keys()
        .iter()
        .copied()
        .zip(fields.values().iter().copied());
    common
        .iter()
        .copied()
        .chain(call)
        .map(|(key, value)| {
            let variant = match value.log_value() {
                LogPrimitive::Str(_) => "str",
                LogPrimitive::I64(_) => "i64",
                LogPrimitive::U64(_) => "u64",
                LogPrimitive::Bool(_) => "bool",
                LogPrimitive::Display(_) => "display",
                LogPrimitive::Debug(_) => "debug",
                _ => "other",
            };
            format!("{key}={variant}:{value}")
        })
        .collect()
}

fn record(
    level: String,
    with_context: bool,
    event: &LogEvent<'_>,
    fields: Vec<String>,
) -> Recorded {
    let site = event.site;
    Recorded {
        level,
        with_context,
        target: site.target,
        module_path: site.module_path,
        file: site.file,
        line: site.line,
        message: event.message.to_string(),
        fields,
    }
}

/// Records a call without a receiver.
#[cgp_impl(new Record)]
impl<'a, Level: Debug> Logger<Level, LogEvent<'a>> {
    fn log(level: Level, event: LogEvent<'a>) {
        let fields = field_texts(&[], &event.fields);
        let recorded = record(format!("{level:?}"), false, &event, fields);
        CALLS_WITHOUT_CONTEXT.with(|calls| calls.borrow_mut().push(recorded));
    }
}

/// Records a call with a receiver into the calling context, with its common fields first.
#[cgp_impl(Record)]
#[uses(HasCommonLogFields, HasRecordedCalls)]
impl<'a, Level: Debug> Logger<Level, LogEventWithContext<'a, Self>> {
    fn log(level: Level, detail: LogEventWithContext<'a, Self>) {
        let fields = detail.context.with_common_log_values(|values| {
            let common: Vec<(&str, &dyn LogValue)> = Self::COMMON_LOG_KEYS
                .iter()
                .copied()
                .zip(values.iter().copied())
                .collect();
            field_texts(&common, &detail.event.fields)
        });
        let recorded = record(format!("{level:?}"), true, &detail.event, fields);
        detail
            .context
            .recorded_calls()
            .lock()
            .unwrap()
            .push(recorded);
    }
}
