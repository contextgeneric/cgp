//! The recording logger the `#[handle_log]` tests wire: it writes each call's level, detail kind,
//! site, message, and fields, each field as its key, its `LogPrimitive` variant, and its text, so a
//! test sees whether a value stayed typed.

use core::cell::RefCell;
use core::fmt::Debug;

use cgp::core::log::{LogFields, LogPrimitive, LogValue, Logger, LoggerComponent};
use cgp::prelude::*;

std::thread_local! {
    static RECORDED: RefCell<Vec<Recorded>> = const { RefCell::new(Vec::new()) };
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

/// The calls recorded on this thread so far, which the call removes.
pub fn take_recorded() -> Vec<Recorded> {
    RECORDED.with(|recorded| recorded.take())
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

fn record(level: String, with_context: bool, event: &LogEvent<'_>, fields: Vec<String>) {
    let site = event.site;
    let recorded = Recorded {
        level,
        with_context,
        target: site.target,
        module_path: site.module_path,
        file: site.file,
        line: site.line,
        message: event.message.to_string(),
        fields,
    };
    RECORDED.with(|calls| calls.borrow_mut().push(recorded));
}

/// Records a call without a receiver.
#[cgp_new_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEvent<'a>> for Record {
    fn log(level: Level, event: LogEvent<'a>) {
        let fields = field_texts(&[], &event.fields);
        record(format!("{level:?}"), false, &event, fields);
    }
}

/// Records a call with a receiver, with the calling context's common fields first.
#[cgp_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEventWithContext<'a, Context>> for Record
where
    Context: HasCommonLogFields,
{
    fn log(level: Level, detail: LogEventWithContext<'a, Context>) {
        let fields = detail.context.with_common_log_values(|values| {
            let common: Vec<(&str, &dyn LogValue)> = Context::COMMON_LOG_KEYS
                .iter()
                .copied()
                .zip(values.iter().copied())
                .collect();
            field_texts(&common, &detail.event.fields)
        });
        record(format!("{level:?}"), true, &detail.event, fields);
    }
}
