//! The two wiring forms of the logging components compile and pass the checks: one provider for
//! every level through an array key, and a provider per level through `open`, with `AnyLogLevel`
//! wired like the level types. Each check fails to compile if a form stops resolving.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_log.md.

use cgp::core::log::{
    CommonLogFieldsGetterComponent, EnableLog, IgnoreLog, LevelDebug, LevelError, LevelInfo,
    LevelTrace, LevelWarn, LogFilterComponent, LoggerComponent, NoCommonLogFields,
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

pub struct PerLevelApp;

delegate_components! {
    PerLevelApp {
        open { LoggerComponent, LogFilterComponent };

        @LogFilterComponent.LevelTrace: IgnoreLog,
        @LoggerComponent.<Detail> LevelTrace.Detail: IgnoreLog,
        @LogFilterComponent.LevelInfo: EnableLog,
        @LoggerComponent.<Detail> LevelInfo.Detail: IgnoreLog,
        @LogFilterComponent.AnyLogLevel: EnableLog,
        @LoggerComponent.<Detail> AnyLogLevel.Detail: IgnoreLog,
    }
}

check_components! {
    PerLevelApp {
        LogFilterComponent: [LevelTrace, LevelInfo, AnyLogLevel],
        LoggerComponent: [
            (LevelInfo, LogEvent<'static>),
            (AnyLogLevel, LogEventWithContext<'static, PerLevelApp>),
        ],
    }
}
