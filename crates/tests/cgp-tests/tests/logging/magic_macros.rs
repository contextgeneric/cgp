//! `#[handle_log]` functions and providers log through the context's wiring: a call whose filter is
//! wired to `IgnoreLog` evaluates nothing, a recorded call carries its site, message, and typed
//! fields after the context's common fields, `log_any_level!` reaches the logger wired for
//! `AnyLogLevel`, a function without a receiver logs a `LogEvent` alone, an `async` function
//! awaits in its fields, a `?` in a field returns from the function, and a field of a `&mut self`
//! method may mutate the context.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use core::cell::Cell;
use core::num::ParseIntError;
use std::sync::Mutex;

use cgp::core::log::{
    IgnoreLog, LevelDebug, LevelInfo, LevelWarn, LoggerComponent, LoggerWithContextComponent,
};
use cgp::core::log_extra::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, LogValue,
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

#[derive(HasField)]
pub struct App {
    pub request_id: u64,
    pub name: String,
    pub next_id: u64,
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    App {
        open { LoggerComponent, LoggerWithContextComponent, LogFilterComponent };

        @[LogFilterComponent, LoggerComponent, LoggerWithContextComponent].LevelDebug: IgnoreLog,
        @LogFilterComponent.[LevelInfo, LevelWarn, AnyLogLevel]: EnableLog,
        @[LoggerComponent, LoggerWithContextComponent].[LevelInfo, LevelWarn, AnyLogLevel]: Record,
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
fn start() {
    log_warn!(pid = 7u32; "started {}", "v1");
}

fn app() -> App {
    App {
        request_id: 7,
        name: "Ada".to_owned(),
        next_id: 0,
        recorded_calls: Mutex::default(),
    }
}

// Property: for all recorded calls, the record carries the call's level, its site's target, module
//   path, file, and line, its formatted message, and each field under its key, with the primitive
//   values kept typed, after the context's common fields.
// Relies on: `LogFields` keeps keys and values aligned by its type; each `LogValue` impl gives its
//   type's variant, by reading; `RequestIdFields` gives one value per common key.
// Reaches: `App` wires INFO's filter to `EnableLog` and its logger to `Record`, and `greet`'s call
//   records `line!()` as its `at` field, written inside the same macro call, so the site's line is
//   checked against the source.
#[test]
fn recorded_call_carries_its_site_message_and_typed_fields() {
    let app = app();
    app.greet();

    let recorded = take_recorded(&app.recorded_calls);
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
//   argument runs, and nothing is recorded; a level whose filter is wired to `IgnoreLog`
//   does not reach a logger.
// Relies on: the visitor places the fields, the message, and the logger call inside the filter's
//   `if`; `IgnoreLog`'s filter returns false, by reading.
// Reaches: `App` wires DEBUG to `IgnoreLog` and INFO to `EnableLog` and `Record`, so the INFO call,
//   written the same way, shows that the DEBUG call stops at its filter.
#[test]
fn filtered_call_evaluates_no_field_or_argument() {
    let counter = Counter(Cell::new(0));

    let app = app();
    app.log_counted(&counter);

    assert_eq!(
        counter.0.get(),
        2,
        "only the INFO call evaluates its field and its argument"
    );
    let recorded = take_recorded(&app.recorded_calls);
    assert_eq!(
        recorded.len(),
        1,
        "only the INFO call records: {recorded:?}"
    );
    assert_eq!(recorded[0].message, "info 2");
    assert_eq!(recorded[0].fields, ["request_id=u64:7", "n=u64:1"]);
}

// Property: a `log_any_level!` call reaches the logger that a context wires for `AnyLogLevel`,
//   with the level its expression gives, evaluated once.
// Relies on: the visitor binds the level in one `let` that both calls read, which
//   `log_handling_desugar`'s expansion test checks for every receiver and context type.
// Reaches: `log_at` takes a closure that counts its calls, and `App` wires `AnyLogLevel` to
//   `EnableLog` and `Record` through the `open` statement's `AnyLogLevel` entries.
#[test]
fn runtime_level_reaches_the_logger_wired_for_any_level() {
    let calls = Cell::new(0);
    let app = app();
    app.log_at(|| {
        calls.set(calls.get() + 1);
        AnyLogLevel::Warn
    });

    assert_eq!(calls.get(), 1, "the level is evaluated once");
    let recorded = take_recorded(&app.recorded_calls);
    assert_eq!(recorded.len(), 1, "the call records once: {recorded:?}");
    assert_eq!(recorded[0].level, "Warn");
    assert_eq!(recorded[0].fields, ["request_id=u64:7", "status=u64:404"]);
}

// Property: a function without a receiver logs a `LogEvent` alone, without the context's common
//   fields.
// Reaches: `start` lacks a receiver, so its call passes `LogEvent`, which `Record` serves without a
//   `HasCommonLogFields` bound and records into the thread-local, where the test reads it.
#[test]
fn static_method_logs_its_event_alone() {
    App::start();

    let recorded = take_recorded_without_context();
    assert_eq!(recorded.len(), 1);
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
// Handled: the fields are awaited into their bindings before the logger call, which builds the
//   event and the message in one statement without an `.await`.
// Reaches: `App` wires INFO to `EnableLog` and `Record`, so the awaited values are recorded.
#[test]
fn async_fields_and_message_await_inside_the_body() {
    let app = app();
    let future = app.load();
    assert_send(&future);

    assert_eq!(futures::executor::block_on(future), 4);
    let recorded = take_recorded(&app.recorded_calls);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].message, "loaded 3");
    assert_eq!(
        recorded[0].fields,
        ["request_id=u64:7", "first=u64:1", "second=u64:2"]
    );
}

#[cgp_fn]
#[handle_log]
fn parse_port(&self, text: &str) -> Result<(), ParseIntError> {
    log_info!(port = text.parse::<u16>()?; "parsed");
    Ok(())
}

// Property: in a call its filter admits, a `?` in a field returns the error from the enclosing
//   function before the logger runs, and on success the call records the field's value.
// Concern: an expansion that evaluated the fields inside a closure would make `?` return from the
//   closure, or fail to compile.
// Handled: the visitor binds the fields as statements of the function's own body, inside the
//   filter's `if`.
// Reaches: `App` wires INFO to `EnableLog` and `Record`, so the call reaches its field; `"80"`
//   parses and `"port"` does not.
#[test]
fn question_mark_in_a_field_returns_its_error_from_the_function() {
    let app = app();

    assert!(app.parse_port("port").is_err(), "the parse error returns");
    assert!(
        take_recorded(&app.recorded_calls).is_empty(),
        "a call whose field returned records nothing"
    );

    assert_eq!(app.parse_port("80"), Ok(()));
    let recorded = take_recorded(&app.recorded_calls);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].fields, ["request_id=u64:7", "port=u64:80"]);
}

/// Advances the context's ID, which needs `&mut self`.
pub trait CanAdvanceId {
    fn advance_id(&mut self) -> u64;
}

impl CanAdvanceId for App {
    fn advance_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

#[cgp_fn]
#[handle_log]
#[uses(CanAdvanceId)]
fn log_next_id(&mut self) {
    log_info!(id = self.advance_id(); "next id");
}

// Property: in a `&mut self` method, a field may borrow the context mutably, and the call then
//   records with the context's common fields.
// Concern: an expansion that borrowed the context for the logger before binding the fields would
//   conflict with the field's mutable borrow, and fail to compile with `E0502`.
// Handled: the visitor binds the fields before the logger call borrows the context.
// Reaches: `App` wires INFO to `EnableLog` and `Record`, so the call reaches its field.
#[test]
fn field_of_a_mut_self_method_may_mutate_the_context() {
    let mut app = app();
    app.log_next_id();

    assert_eq!(app.next_id, 1, "the field ran once");
    let recorded = take_recorded(&app.recorded_calls);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].fields, ["request_id=u64:7", "id=u64:1"]);
}
