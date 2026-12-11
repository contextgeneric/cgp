//! A `#[handle_log]` provider logs from a method with a receiver and from one without, each through
//! the logger its receiver picks.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use std::sync::Mutex;

use cgp::core::log::{LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{
    CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, NoCommonLogFields,
};
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded, take_recorded_without_context};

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

#[derive(Default, HasField)]
pub struct App {
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    App {
        [LoggerComponent, LoggerWithContextComponent]: Record,
        LogFilterComponent: EnableLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
        ServerComponent: ServeAndLog,
    }
}

// Property: a provider's method with a receiver logs through `CanLogWithContext`, and one without
//   through `CanLog`, as in a `#[cgp_fn]` function.
// Reaches: `Record` records a call through `log_with_context` into the calling context and one
//   through `log` into the thread-local, so where each record is stored shows the logger its call
//   reached.
#[test]
fn provider_methods_log_with_and_without_a_receiver() {
    let app = App::default();
    app.serve(8080);
    <App as CanServe>::start();

    let with_context = take_recorded(&app.recorded_calls);
    assert_eq!(with_context.len(), 1, "`serve` records into its context");
    assert_eq!(with_context[0].fields, ["port=u64:8080"]);
    let without_context = take_recorded_without_context();
    assert_eq!(
        without_context.len(),
        1,
        "`start` records without a context"
    );
    assert_eq!(without_context[0].message, "starting");
}
