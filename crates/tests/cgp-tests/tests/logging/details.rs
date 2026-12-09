//! Both log details reach the provider their level is wired to, through the bounds a log call
//! writes: a call with a receiver passes a `LogEventWithContext` that lends the provider the
//! context and its common fields, and a call without one passes a `LogEvent`.
//!
//! See cgp-knowledge-base/cgp/reference/types/log_event.md and
//! cgp-knowledge-base/cgp/reference/components/has_common_log_fields.md.

use core::cell::RefCell;
use core::fmt::Debug;

use cgp::core::field::traits::HasField;
use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LevelWarn, LogFields,
    LogFilterComponent, LogPrimitive, LogSite, LogValue, Logger, LoggerComponent,
};
use cgp::prelude::*;

std::thread_local! {
    static RECORDED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Describes a value by its `LogPrimitive` variant, so a record shows whether it stayed typed.
fn describe(value: &dyn LogValue) -> String {
    match value.log_value() {
        LogPrimitive::U64(n) => format!("u64:{n}"),
        LogPrimitive::Str(s) => format!("str:{s}"),
        _ => format!("other:{value}"),
    }
}

fn record(level: &dyn Debug, event: &LogEvent<'_>, common: &[(&str, &dyn LogValue)]) {
    let fields = event
        .fields
        .keys()
        .iter()
        .copied()
        .zip(event.fields.values().iter().copied());
    let fields: Vec<String> = common
        .iter()
        .copied()
        .chain(fields)
        .map(|(key, value)| format!("{key}={}", describe(value)))
        .collect();
    let line = format!(
        "{level:?} {}@{}: {} [{}]",
        event.site.target,
        event.site.line,
        event.message,
        fields.join(" ")
    );
    RECORDED.with(|recorded| recorded.borrow_mut().push(line));
}

#[cgp_new_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEvent<'a>> for RecordEvent {
    fn log(level: Level, event: LogEvent<'a>) {
        record(&level, &event, &[]);
    }
}

#[cgp_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEventWithContext<'a, Context>>
    for RecordEvent
where
    Context: HasCommonLogFields,
{
    fn log(level: Level, detail: LogEventWithContext<'a, Context>) {
        detail.context.with_common_log_values(|values| {
            let common: Vec<(&str, &dyn LogValue)> = Context::COMMON_LOG_KEYS
                .iter()
                .copied()
                .zip(values.iter().copied())
                .collect();
            record(&level, &detail.event, &common);
        });
    }
}

#[cgp_new_provider]
impl<Context> CommonLogFieldsGetter<Context> for RequestIdFields
where
    Context: HasField<Symbol!("request_id"), Value = u64>,
{
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

    fn with_common_log_values<R>(context: &Context, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R {
        f(&[context.get_field(PhantomData::<Symbol!("request_id")>)])
    }
}

#[derive(HasField)]
pub struct App {
    pub request_id: u64,
}

delegate_components! {
    App {
        open { LoggerComponent, LogFilterComponent };

        @LogFilterComponent.LevelWarn: EnableLog,
        @LoggerComponent.<Detail> LevelWarn.Detail: RecordEvent,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

static SITE: LogSite = LogSite::new("logging::details", "cgp_tests", "details.rs", 7);
const KEYS: [&str; 2] = ["port", "peer"];

/// A call with a receiver, under the bounds a log call in a method of `Context` writes.
fn log_with_receiver<Context>(context: &Context, port: u16)
where
    Context: CanFilterLog<LevelWarn> + for<'a> CanLog<LevelWarn, LogEventWithContext<'a, Context>>,
{
    if Context::log_enabled(&LevelWarn, &SITE, &KEYS) {
        Context::log(
            LevelWarn,
            LogEventWithContext {
                context,
                event: LogEvent {
                    site: &SITE,
                    message: format_args!("slow on {port}"),
                    fields: LogFields::new(&KEYS, &[&port, &"10.0.0.1"]),
                },
            },
        );
    }
}

/// A call without a receiver, under the bounds a log call in a static method writes.
fn log_without_receiver<Context>(port: u16)
where
    Context: CanFilterLog<LevelWarn> + for<'a> CanLog<LevelWarn, LogEvent<'a>>,
{
    if Context::log_enabled(&LevelWarn, &SITE, &KEYS) {
        Context::log(
            LevelWarn,
            LogEvent {
                site: &SITE,
                message: format_args!("slow on {port}"),
                fields: LogFields::new(&KEYS, &[&port, &"10.0.0.1"]),
            },
        );
    }
}

fn take_recorded() -> Vec<String> {
    RECORDED.with(|recorded| recorded.take())
}

// Property: for all calls at a level whose filter and logger are wired, the logger receives the
//   call's level, its site, its message, and each field under its key, with the numbers and
//   strings kept typed.
// Relies on: `LogFields::new` pairs each key with the value at its index, by its type; the
//   `LogValue` impls of `u16` and `&str`, by reading.
// Reaches: `App` wires WARN to `EnableLog` and `RecordEvent`, which serves `LogEvent`.
#[test]
fn call_without_receiver_passes_its_site_message_and_typed_fields() {
    log_without_receiver::<App>(8080);
    assert_eq!(
        take_recorded(),
        ["LevelWarn logging::details@7: slow on 8080 [port=u64:8080 peer=str:10.0.0.1]"],
    );
}

// Property: for all calls with a receiver, the logger receives the calling context, so a provider
//   that serves `LogEventWithContext` reads the context's common fields beside the call's own.
// Relies on: `RequestIdFields` gives one value per key in `COMMON_LOG_KEYS`, as
//   `HasCommonLogFields` requires; `RecordEvent` records the common fields first.
// Reaches: `App` wires `RecordEvent`, whose `LogEventWithContext` impl needs
//   `HasCommonLogFields`, which `App` wires to `RequestIdFields`.
#[test]
fn call_with_receiver_lends_the_context_and_its_common_fields() {
    log_with_receiver(&App { request_id: 7 }, 8080);
    assert_eq!(
        take_recorded(),
        [
            "LevelWarn logging::details@7: slow on 8080 [request_id=u64:7 port=u64:8080 peer=str:10.0.0.1]"
        ],
    );
}
