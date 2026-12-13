//! `#[handle_log]` on a module rewrites the magic macros in every function and joins their bounds
//! into one predicate on both impls, so a context that wires the logging components runs them.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::core::log::{
    CommonLogFieldsGetterComponent, IgnoreLog, LogFilterComponent, LoggerComponent,
    LoggerWithContextComponent, NoCommonLogFields,
};
use cgp::prelude::*;

#[cgp_module]
#[handle_log]
pub mod jobs {
    /// Runs a job, logging its start through the private helper.
    pub fn run_job(&self, #[implicit] name: &str) -> usize {
        log_info!("running {name}");
        self.finish(name)
    }

    fn finish(&self, name: &str) -> usize {
        log_debug!(len = name.len(); "finished");
        name.len()
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        [LoggerComponent, LoggerWithContextComponent, LogFilterComponent]: IgnoreLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

// Property: a module whose public and private functions log at different levels applies to a
//   context that wires the loggers and the filter for those levels, and its functions return
//   their results.
// Relies on: `#[handle_log]`'s rewrite of the magic macros, which the `logging` target covers.
// Reaches: `IgnoreLog` answers the filter with `false`, so the calls compile and skip their
//   messages, and the result shows the functions ran.
#[test]
fn logging_module_runs_on_a_wired_context() {
    let app = App {
        name: "nightly".into(),
    };
    assert_eq!(app.run_job(), 7);
}
