//! A call with a receiver passes a `LogEventWithContext` that lends the logger the calling
//! context, through the bounds a log call in a method writes, so the logger can read the context's
//! common fields beside the call's own.
//!
//! See cgp-knowledge-base/cgp/reference/types/log_event.md and
//! cgp-knowledge-base/cgp/reference/components/has_common_log_fields.md.

use core::cell::RefCell;
use core::fmt::Debug;

use cgp::core::field::traits::HasField;
use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LevelWarn, LogFields,
    LogFilterComponent, LogSite, LogValue, Logger, LoggerComponent,
};
use cgp::prelude::*;

std::thread_local! {
    static RECORDED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Records the context's common fields, then the call's own, as `key=value`.
#[cgp_new_provider]
impl<'a, Context, Level: Debug> Logger<Context, Level, LogEventWithContext<'a, Context>>
    for RecordWithCommonFields
where
    Context: HasCommonLogFields,
{
    fn log(level: Level, detail: LogEventWithContext<'a, Context>) {
        let fields = &detail.event.fields;
        let line = detail.context.with_common_log_values(|common| {
            let pairs = Context::COMMON_LOG_KEYS
                .iter()
                .zip(common)
                .chain(fields.keys().iter().zip(fields.values()));
            let pairs: Vec<String> = pairs.map(|(key, value)| format!("{key}={value}")).collect();
            format!("{level:?}: {} [{}]", detail.event.message, pairs.join(" "))
        });
        RECORDED.with(|recorded| recorded.borrow_mut().push(line));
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
        @LoggerComponent.<Detail> LevelWarn.Detail: RecordWithCommonFields,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// A call with a receiver, under the bounds a log call in a method of `Context` writes.
fn log_slow<Context>(context: &Context, port: u16)
where
    Context: CanFilterLog<LevelWarn> + for<'a> CanLog<LevelWarn, LogEventWithContext<'a, Context>>,
{
    static SITE: LogSite = LogSite::new("logging::details", module_path!(), file!(), line!());
    const KEYS: [&str; 1] = ["port"];

    if Context::log_enabled(&LevelWarn, &SITE, &KEYS) {
        Context::log(
            LevelWarn,
            LogEventWithContext {
                context,
                event: LogEvent {
                    site: &SITE,
                    message: format_args!("slow"),
                    fields: LogFields::new(&KEYS, &[&port]),
                },
            },
        );
    }
}

// Property: for all calls with a receiver whose level is wired, the logger receives the calling
//   context, so a logger that serves `LogEventWithContext` reads that context's common fields.
// Relies on: `RequestIdFields` gives one value per key in `COMMON_LOG_KEYS`, as
//   `HasCommonLogFields` requires; the logger writes the common fields before the call's own.
// Reaches: `App` wires WARN's filter to `EnableLog` and its logger, for any detail, to
//   `RecordWithCommonFields`, whose impl for `LogEventWithContext` needs the `HasCommonLogFields`
//   that `App` wires to `RequestIdFields`; two contexts with different IDs show that the value comes
//   from the calling one.
#[test]
fn call_with_receiver_lends_the_calling_context_and_its_common_fields() {
    log_slow(&App { request_id: 7 }, 8080);
    log_slow(&App { request_id: 9 }, 8081);
    let recorded = RECORDED.with(|recorded| recorded.take());
    assert_eq!(
        recorded,
        [
            "LevelWarn: slow [request_id=7 port=8080]",
            "LevelWarn: slow [request_id=9 port=8081]",
        ],
    );
}
