use cgp_macro::{cgp_new_provider, cgp_provider};

use crate::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogFilter, LogFilterComponent, LogSite,
    LogValue, Logger, LoggerComponent,
};

/// Gives an empty set of common fields, for a context without them.
#[cgp_new_provider]
impl<Context> CommonLogFieldsGetter<Context> for NoCommonLogFields {
    const COMMON_LOG_KEYS: &'static [&'static str] = &[];

    fn with_common_log_values<R>(_context: &Context, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R {
        f(&[])
    }
}

/// Discards every log call: its filter answers `false` and its logger does nothing, so wiring a
/// level's filter to it removes that level's calls at compile time, field expressions included.
#[cgp_new_provider]
impl<Context, Level, Detail> Logger<Context, Level, Detail> for IgnoreLog {
    fn log(_level: Level, _detail: Detail) {}
}

#[cgp_provider]
impl<Context, Level> LogFilter<Context, Level> for IgnoreLog {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        false
    }
}

/// Admits every log call, for a context whose logger filters for itself, such as a user's own
/// backend or a library backend wired to recheck.
#[cgp_new_provider]
impl<Context, Level> LogFilter<Context, Level> for EnableLog {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        true
    }
}
