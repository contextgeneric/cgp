//! Calls from one `#[handle_log]` call site on two contexts each reach the logger with their own
//! context, so each record carries that context's common fields and lands in that context. Every
//! context the function runs on shares the call site's `static LogSite`, so nothing that belongs to
//! one context may stay with the site.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md and
//! cgp-knowledge-base/cgp/reference/components/has_common_log_fields.md.

use std::sync::Mutex;

use cgp::core::log::{LevelWarn, LoggerWithContextComponent};
use cgp::core::log_extra::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, LogValue,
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

/// Logs one WARN call with a receiver.
#[cgp_fn]
#[handle_log]
fn log_slow(&self, port: u16) {
    log_warn!(port = port; "slow");
}

// Property: for all calls with a receiver from one call site, the logger receives the calling
//   context as `self`, so it reads that context's common fields and records into that context.
// Relies on: `RequestIdFields` gives one value per key in `COMMON_LOG_KEYS`, as
//   `HasCommonLogFields` requires; `Record` writes the common fields before the call's own.
// Reaches: `App` wires WARN's filter to `EnableLog` and its logger with a context to `Record`,
//   whose `LoggerWithContext` impl needs the `HasCommonLogFields` that `App` wires to
//   `RequestIdFields`. `log_slow` runs on two contexts with different IDs through its one call site,
//   so each record shows its ID only if each call passed its own context.
#[test]
fn calls_from_one_site_carry_each_calling_contexts_common_fields() {
    let first = App {
        request_id: 7,
        recorded_calls: Mutex::default(),
    };
    let second = App {
        request_id: 9,
        recorded_calls: Mutex::default(),
    };

    first.log_slow(8080);
    second.log_slow(8081);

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
