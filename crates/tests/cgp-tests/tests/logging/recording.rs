//! The recording logger the logging tests wire: it writes each call's level, site, message, and
//! fields, each field as its key, its `LogPrimitive` variant, and its text, so a test sees whether
//! a value stayed typed. A call with a receiver records into the calling context's
//! `recorded_calls` field, which the logger reads through `HasRecordedCalls` on the `self` that
//! `log_with_context` receives; a call without a receiver logs through `log`, which lacks a
//! context, so it records into a thread-local.

use core::cell::RefCell;
use core::fmt::Debug;
use std::sync::Mutex;

use cgp::core::log::{Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};
use cgp::core::log_extra::{LogFields, LogPrimitive, LogValue};
use cgp::prelude::*;

std::thread_local! {
    static CALLS_WITHOUT_CONTEXT: RefCell<Vec<Recorded>> = const { RefCell::new(Vec::new()) };
}

/// Gives the calls recorded into a context, held in a `Mutex` so that the context stays `Sync` and an
/// `async` call that borrows it stays `Send`.
#[cgp_auto_getter]
pub trait HasRecordedCalls {
    fn recorded_calls(&self) -> &Mutex<Vec<Recorded>>;
}

/// One recorded call.
#[derive(Clone, Debug, PartialEq)]
pub struct Recorded {
    pub level: String,
    pub target: &'static str,
    pub module_path: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub message: String,
    pub fields: Vec<String>,
}

/// Removes and returns the calls recorded into `calls` so far.
pub fn take_recorded(calls: &Mutex<Vec<Recorded>>) -> Vec<Recorded> {
    core::mem::take(&mut *calls.lock().unwrap())
}

/// Removes and returns the calls without a receiver recorded on this thread so far.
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

fn record(level: String, event: &LogEvent<'_>, fields: Vec<String>) -> Recorded {
    let site = event.site;
    Recorded {
        level,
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
        let recorded = record(format!("{level:?}"), &event, fields);
        CALLS_WITHOUT_CONTEXT.with(|calls| calls.borrow_mut().push(recorded));
    }
}

/// Records a call with a receiver into the calling context, with its common fields first.
#[cgp_impl(Record)]
#[uses(HasCommonLogFields, HasRecordedCalls)]
impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(&self, level: Level, event: LogEvent<'a>) {
        let fields = self.with_common_log_values(|values| {
            let common: Vec<(&str, &dyn LogValue)> = Self::COMMON_LOG_KEYS
                .iter()
                .copied()
                .zip(values.iter().copied())
                .collect();
            field_texts(&common, &event.fields)
        });
        let recorded = record(format!("{level:?}"), &event, fields);
        self.recorded_calls().lock().unwrap().push(recorded);
    }
}
