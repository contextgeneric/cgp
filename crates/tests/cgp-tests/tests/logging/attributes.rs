//! An attribute on a magic macro acts as it does on another macro call: a `#[cfg]` removes the
//! call with its fields.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use core::cell::Cell;
use std::sync::Mutex;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::core::log::{
    CommonLogFieldsGetterComponent, EnableLog, LevelInfo, LogFilterComponent,
    LoggerWithContextComponent, NoCommonLogFields,
};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

use super::recording::{Record, Recorded, take_recorded};

#[derive(HasField)]
pub struct App {
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    App {
        open { LogFilterComponent, LoggerWithContextComponent };

        @LogFilterComponent.[LevelInfo, AnyLogLevel]: EnableLog,
        @LoggerWithContextComponent.[LevelInfo, AnyLogLevel]: Record,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}

/// Counts the evaluations of the fields.
pub struct Counter(Cell<u32>);

impl Counter {
    fn bump(&self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }

    fn fail(&self) -> Result<u32, String> {
        self.bump();
        Err("failure".to_owned())
    }
}

#[cgp_fn]
#[handle_log]
#[handle_error]
pub fn log_steps(&self, counter: &Counter) {
    #[cfg(true)]
    log_info!(n = counter.bump(); "kept");
    #[cfg(false)]
    log_info!(n = counter.bump(); "removed");
    #[cfg(false)]
    log_any_level!(AnyLogLevel::from(LevelInfo), n = counter.bump(); "removed");
    #[cfg(true)]
    log_info!(failed = counter.fail().raise_error::<String>().is_err(); "kept field");
    #[cfg(false)]
    log_info!(failed = counter.fail().raise_error::<String>().is_err(); "removed");
    let ((),) = (
        log_info!("kept element"),
        #[cfg(false)]
        log_info!(n = counter.bump(); "removed element"),
    );
    #[cfg(false)]
    log_info!(n = counter.bump(); "removed tail")
}

// Property: for a macro of a fixed level and `log_any_level!`, as a statement, an element, and a
//   tail, a call under a `#[cfg]` that is off records nothing and evaluates none of its fields,
//   also when a field holds a magic method, which `#[handle_error]` rewrites inside the block.
// Relies on: `cgp-macro-tests`' `log_handling_desugar/attributes.rs`, by which the attribute stands
//   on the block.
// Reaches: `App` enables both levels, so each call would be recorded, as the kept ones are.
// Concern: the attributes were lost, so such a call logged in every configuration.
// Handled: the visitor gives the attributes to the block.
#[test]
fn call_that_is_configured_out_logs_nothing() {
    let app = App {
        recorded_calls: Mutex::default(),
    };
    let counter = Counter(Cell::new(0));
    app.log_steps(&counter);

    let messages: Vec<String> = take_recorded(&app.recorded_calls)
        .into_iter()
        .map(|record| record.message)
        .collect();
    assert_eq!(messages, ["kept", "kept field", "kept element"]);
    assert_eq!(counter.0.get(), 2);
}
