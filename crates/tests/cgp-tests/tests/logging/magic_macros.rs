//! `#[handle_log]` functions and providers log through the context's wiring: a call whose filter is
//! wired to `IgnoreLog` evaluates nothing, a recorded call carries its site, message, and typed
//! fields after the context's common fields, `log_any_level!` passes its level once, and a function
//! without a receiver logs a `LogEvent` alone.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use core::cell::Cell;

use cgp::core::field::traits::HasField;
use cgp::core::log::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, IgnoreLog, LevelDebug,
    LevelError, LevelInfo, LevelWarn, LogFilterComponent, LogValue, LoggerComponent,
};
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded};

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
    pub name: String,
}

delegate_components! {
    App {
        open { LoggerComponent, LogFilterComponent };

        @LogFilterComponent.LevelDebug: IgnoreLog,
        @LoggerComponent.<Detail> LevelDebug.Detail: IgnoreLog,
        @LogFilterComponent.[LevelInfo, LevelWarn, LevelError, AnyLogLevel]: EnableLog,
        @LoggerComponent.<Detail> LevelInfo.Detail: Record,
        @LoggerComponent.<Detail> LevelWarn.Detail: Record,
        @LoggerComponent.<Detail> LevelError.Detail: Record,
        @LoggerComponent.<Detail> AnyLogLevel.Detail: Record,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// Counts the evaluations of the expressions a call passes.
pub struct Counter(Cell<u32>);

impl Counter {
    fn bump(&self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

#[cgp_fn]
#[handle_log]
fn greet(&self, #[implicit] name: &str) {
    let peer = (10, 20);
    log_info!(count = 3u64, flag = true, label = "x", %name, ?peer, at = line!(); "hello {name}");
}

#[cgp_fn]
#[handle_log]
fn log_counted(&self, counter: &Counter) {
    log_debug!(n = counter.bump(); "debug {}", counter.bump());
    log_info!(n = counter.bump(); "info {}", counter.bump());
}

#[cgp_fn]
#[handle_log]
fn log_at(&self, level: impl Fn() -> AnyLogLevel) {
    log_any_level!(level(), status = 404u16; "at runtime");
}

#[cgp_fn]
#[handle_log]
fn audit(&self) {
    log_error!(target: "app::audit", "denied");
}

#[cgp_fn]
#[handle_log]
fn start() {
    log_warn!(pid = 7u32; "started {}", "v1");
}

fn app() -> App {
    App {
        request_id: 7,
        name: "Ada".to_owned(),
    }
}

// Property: for all recorded calls, the record carries the call's level, its site's target, module
//   path, file, and line, its formatted message, and each field under its key, with the primitive
//   values kept typed, after the context's common fields (G2).
// Relies on: `LogFields` keeps keys and values aligned by its type; each `LogValue` impl gives its
//   type's variant, by reading; `RequestIdFields` gives one value per common key.
// Reaches: `App` wires INFO's filter to `EnableLog` and its logger to `Record`, and `greet`'s call
//   records `line!()` as its `at` field, written inside the same macro call, so the site's line is
//   checked against the source.
#[test]
fn recorded_call_carries_its_site_message_and_typed_fields() {
    app().greet();

    let recorded = take_recorded();
    assert_eq!(
        recorded.len(),
        1,
        "the INFO call records once: {recorded:?}"
    );
    let line = recorded[0].line;
    assert_eq!(
        recorded,
        [Recorded {
            level: "LevelInfo".to_owned(),
            with_context: true,
            target: module_path!(),
            module_path: module_path!(),
            file: file!(),
            line,
            message: "hello Ada".to_owned(),
            fields: vec![
                "request_id=u64:7".to_owned(),
                "count=u64:3".to_owned(),
                "flag=bool:true".to_owned(),
                "label=str:x".to_owned(),
                "name=display:Ada".to_owned(),
                "peer=debug:(10, 20)".to_owned(),
                format!("at=u64:{line}"),
            ],
        }],
    );
}

// Property: for all calls whose filter returns false, neither a field expression nor a format
//   argument runs, and nothing is recorded (G1); a level whose filter is wired to `IgnoreLog`
//   reaches no logger (G3).
// Relies on: the visitor places the fields, the message, and the `log` call inside the filter's
//   `if`; `IgnoreLog`'s filter returns false, by reading.
// Reaches: `App` wires DEBUG to `IgnoreLog` and INFO to `EnableLog` and `Record`, so the INFO call,
//   written the same way, shows that the DEBUG call stops at its filter.
#[test]
fn filtered_call_evaluates_no_field_or_argument() {
    let counter = Counter(Cell::new(0));

    app().log_counted(&counter);

    assert_eq!(
        counter.0.get(),
        2,
        "only the INFO call evaluates its field and its argument"
    );
    let recorded = take_recorded();
    assert_eq!(
        recorded.len(),
        1,
        "only the INFO call records: {recorded:?}"
    );
    assert_eq!(recorded[0].message, "info 2");
    assert_eq!(recorded[0].fields, ["request_id=u64:7", "n=u64:1"]);
}

// Property: `log_any_level!` evaluates its level once, before the filter, and passes that
//   `AnyLogLevel` to the logger, for every standard level.
// Relies on: the visitor binds the level in one `let` that both calls read.
// Reaches: `log_at` takes a closure that counts its calls, and `App` wires `AnyLogLevel` to
//   `EnableLog` and `Record`, so every level reaches the logger.
#[test]
fn runtime_level_is_evaluated_once_and_passed_through() {
    for level in [
        AnyLogLevel::Trace,
        AnyLogLevel::Debug,
        AnyLogLevel::Info,
        AnyLogLevel::Warn,
        AnyLogLevel::Error,
    ] {
        let calls = Cell::new(0);
        app().log_at(|| {
            calls.set(calls.get() + 1);
            level
        });

        assert_eq!(calls.get(), 1, "the level of {level:?} is evaluated once");
        let recorded = take_recorded();
        assert_eq!(recorded.len(), 1, "{level:?} records once");
        assert_eq!(recorded[0].level, format!("{level:?}"));
        assert_eq!(recorded[0].fields, ["request_id=u64:7", "status=u64:404"]);
    }
}

// Property: a call's `target:` names its site's target, and its module path stays the module's.
// Reaches: `App` wires ERROR to `EnableLog` and `Record`, so the call records its site.
#[test]
fn target_names_the_site() {
    app().audit();

    let recorded = take_recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].target, "app::audit");
    assert_eq!(recorded[0].module_path, module_path!());
}

// Property: a function without a receiver logs a `LogEvent` alone, without the context's common
//   fields (G6).
// Reaches: `start` has no receiver, so its call passes `LogEvent`, which `Record` serves without a
//   `HasCommonLogFields` bound.
#[test]
fn static_method_logs_its_event_alone() {
    App::start();

    let recorded = take_recorded();
    assert_eq!(recorded.len(), 1);
    assert!(!recorded[0].with_context, "the detail is a `LogEvent`");
    assert_eq!(recorded[0].message, "started v1");
    assert_eq!(recorded[0].fields, ["pid=u64:7"]);
}

async fn fetch(value: u64) -> u64 {
    value
}

#[cgp_fn]
#[async_trait]
#[handle_log]
async fn load(&self) -> u64 {
    log_info!(first = fetch(1).await, second = fetch(2).await; "loaded {}", fetch(3).await);
    fetch(4).await
}

fn assert_send<T: Send>(_: &T) {}

// Property: the fields and the message run inside the function's own `async` body, so an `.await`
//   among them runs there, and the function's future stays `Send` while the call borrows the
//   context.
// Concern: an expansion that held the type-erased fields or the `fmt::Arguments` across an
//   `.await` would make the future not `Send`, or fail to compile.
// Handled: the fields are awaited into their bindings before the `log` call, which builds the
//   detail and the message in one statement without an `.await`.
// Reaches: `App` wires INFO to `EnableLog` and `Record`, so the awaited values are recorded.
#[test]
fn async_fields_and_message_await_inside_the_body() {
    let app = app();
    let future = app.load();
    assert_send(&future);

    assert_eq!(futures::executor::block_on(future), 4);
    let recorded = take_recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].message, "loaded 3");
    assert_eq!(
        recorded[0].fields,
        ["request_id=u64:7", "first=u64:1", "second=u64:2"]
    );
}
