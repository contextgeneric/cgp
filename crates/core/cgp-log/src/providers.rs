use cgp_macro::cgp_impl;

use crate::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogFilter, LogFilterComponent, LogSite,
    LogValue, Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent,
};

/// Gives an empty set of common fields, for a context without them.
pub struct NoCommonLogFields;

#[cgp_impl(NoCommonLogFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &[];

    fn with_common_log_values<R>(&self, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R {
        f(&[])
    }
}

/// Discards every log call: its filter answers `false` and both its loggers do nothing, so wiring a
/// level's filter to it removes that level's calls at compile time, field expressions included.
pub struct IgnoreLog;

#[cgp_impl(IgnoreLog)]
impl<Level, Detail> Logger<Level, Detail> {
    fn log(_level: Level, _detail: Detail) {}
}

#[cgp_impl(IgnoreLog)]
impl<Level, Detail> LoggerWithContext<Level, Detail> {
    fn log_with_context(&self, _level: Level, _detail: Detail) {}
}

#[cgp_impl(IgnoreLog)]
impl<Level> LogFilter<Level> {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        false
    }
}

/// Admits every log call, for a context whose logger filters for itself, such as a user's own
/// backend or a library backend wired to recheck.
pub struct EnableLog;

#[cgp_impl(EnableLog)]
impl<Level> LogFilter<Level> {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        true
    }
}
