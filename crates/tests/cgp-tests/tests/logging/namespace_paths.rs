//! Every logging component registers a path in `DefaultNamespace`: both loggers under
//! `@cgp.core.log.logger`, the filter under `@cgp.core.log.filter`, and the common fields under
//! `@cgp.core.log.fields`. A context that joins the namespace wires each role by its path, and the
//! check fails to compile if a component's route stops resolving at its path.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md.

use cgp::core::log::{
    IgnoreLog, LevelInfo, LevelTrace, LoggerComponent, LoggerWithContextComponent,
};
use cgp::core::log_extra::{CommonLogFieldsGetterComponent, LogFilterComponent, NoCommonLogFields};
use cgp::prelude::*;

pub struct PathsApp;

delegate_components! {
    PathsApp {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: IgnoreLog,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}

check_components! {
    PathsApp {
        LoggerComponent: [(LevelInfo, LogEvent<'static>), (AnyLogLevel, LogEvent<'static>)],
        LoggerWithContextComponent: [(LevelTrace, LogEvent<'static>)],
        LogFilterComponent: [LevelInfo, AnyLogLevel],
        CommonLogFieldsGetterComponent,
    }
}
