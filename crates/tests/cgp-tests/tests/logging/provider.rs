//! A `#[handle_log]` provider logs from a method with a receiver and from one without, each through
//! the detail its receiver picks.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use cgp::core::log::{
    CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, LoggerComponent,
    NoCommonLogFields,
};
use cgp::prelude::*;

use super::recording::{Record, take_recorded};

#[cgp_component(Server)]
pub trait CanServe {
    fn serve(&self, port: u16);

    fn start();
}

#[cgp_impl(new ServeAndLog)]
#[handle_log]
impl Server {
    fn serve(&self, port: u16) {
        log_info!(port = port; "serving");
    }

    fn start() {
        log_info!("starting");
    }
}

pub struct App;

delegate_components! {
    App {
        LoggerComponent: Record,
        LogFilterComponent: EnableLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
        ServerComponent: ServeAndLog,
    }
}

// Property: a provider's method with a receiver passes `LogEventWithContext`, and one without
//   passes `LogEvent`, as in a `#[cgp_fn]` function (G2, G6).
#[test]
fn provider_methods_log_with_and_without_a_receiver() {
    App.serve(8080);
    <App as CanServe>::start();

    let recorded = take_recorded();
    assert_eq!(recorded.len(), 2);
    assert!(recorded[0].with_context, "`serve` passes its context");
    assert_eq!(recorded[0].fields, ["port=u64:8080"]);
    assert!(!recorded[1].with_context, "`start` passes a `LogEvent`");
    assert_eq!(recorded[1].message, "starting");
}
