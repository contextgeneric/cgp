//! The array-key form, which wires both logging components for every level in one entry, passes
//! the checks for every level type, `AnyLogLevel` included, and both details. The check fails to
//! compile if the form stops resolving; the per-level form through `open` is exercised by the other
//! tests of this target.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md.

use cgp::core::log::{
    CommonLogFieldsGetterComponent, IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace,
    LevelWarn, LogFilterComponent, LoggerComponent, NoCommonLogFields,
};
use cgp::prelude::*;

pub struct EveryLevelApp;

delegate_components! {
    EveryLevelApp {
        [LoggerComponent, LogFilterComponent]: IgnoreLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

check_components! {
    EveryLevelApp {
        LogFilterComponent: [LevelTrace, LevelDebug, LevelInfo, LevelWarn, LevelError, AnyLogLevel],
        LoggerComponent: [
            (LevelTrace, LogEvent<'static>),
            (AnyLogLevel, LogEventWithContext<'static, EveryLevelApp>),
        ],
        CommonLogFieldsGetterComponent,
    }
}
