//! A call with a receiver logs through `log_with_context` on the calling context, so the logger
//! reads that context's common fields beside the call's own and records into that context. The test
//! writes the call by hand, under the bounds a log call in a method takes.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md and
//! cgp-knowledge-base/cgp/reference/components/has_common_log_fields.md.

use std::sync::Mutex;

use cgp::core::log::{LevelWarn, LoggerWithContextComponent};
use cgp::core::log_extra::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LogFields,
    LogFilterComponent, LogSite, LogValue,
};
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded};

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
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    App {
        open { LoggerWithContextComponent, LogFilterComponent };

        @LogFilterComponent.LevelWarn: EnableLog,
        @LoggerWithContextComponent.LevelWarn: Record,
        CommonLogFieldsGetterComponent: RequestIdFields,
    }
}

/// A call with a receiver, under the bounds a log call in a method of `Context` writes.
fn log_slow<Context>(context: &Context, port: u16)
where
    Context: CanFilterLog<LevelWarn> + for<'a> CanLogWithContext<LevelWarn, LogEvent<'a>>,
{
    static SITE: LogSite = LogSite::new("logging::details", module_path!(), file!(), line!());
    const KEYS: [&str; 1] = ["port"];

    if Context::log_enabled(&LevelWarn, &SITE, &KEYS) {
        context.log_with_context(
            LevelWarn,
            LogEvent {
                site: &SITE,
                message: format_args!("slow"),
                fields: LogFields::new(&KEYS, &[&port]),
            },
        );
    }
}

// Property: for all calls with a receiver whose level is wired, the logger receives the calling
//   context as `self`, so it reads that context's common fields.
// Relies on: `RequestIdFields` gives one value per key in `COMMON_LOG_KEYS`, as
//   `HasCommonLogFields` requires; the logger writes the common fields before the call's own.
// Reaches: `App` wires WARN's filter to `EnableLog` and its logger with a context, for any detail,
//   to `Record`, whose `LoggerWithContext` impl needs the `HasCommonLogFields` that `App` wires to
//   `RequestIdFields`; two contexts with different IDs each record into their own field, so each
//   record shows that the value comes from the calling context.
#[test]
fn call_with_receiver_passes_the_calling_context_and_its_common_fields() {
    let first = App {
        request_id: 7,
        recorded_calls: Mutex::default(),
    };
    let second = App {
        request_id: 9,
        recorded_calls: Mutex::default(),
    };

    log_slow(&first, 8080);
    log_slow(&second, 8081);

    let calls = |app: &App| -> Vec<(String, String, Vec<String>)> {
        take_recorded(&app.recorded_calls)
            .into_iter()
            .map(|recorded| (recorded.level, recorded.message, recorded.fields))
            .collect()
    };
    let call = |port: &str, id: &str| {
        (
            "LevelWarn".to_owned(),
            "slow".to_owned(),
            vec![format!("request_id=u64:{id}"), format!("port=u64:{port}")],
        )
    };
    assert_eq!(calls(&first), [call("8080", "7")]);
    assert_eq!(calls(&second), [call("8081", "9")]);
}
