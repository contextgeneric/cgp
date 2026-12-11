use cgp_macro::cgp_impl;

use crate::{CanLog, Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};

/// Discards every log call: both its loggers do nothing, and its filter, which `cgp-log-extra`
/// implements, answers `false`, so wiring a level's filter to it removes that level's calls at
/// compile time, field expressions included.
pub struct IgnoreLog;

#[cgp_impl(IgnoreLog)]
impl<Level, Detail> Logger<Level, Detail> {
    fn log(_level: Level, _detail: Detail) {}
}

#[cgp_impl(IgnoreLog)]
impl<Level, Detail> LoggerWithContext<Level, Detail> {
    fn log_with_context(&self, _level: Level, _detail: Detail) {}
}

/// Serves a log call with a receiver through the context's own `CanLog`, discarding the context,
/// for a context whose logger implements only `Logger`.
pub struct LogWithoutContext;

#[cgp_impl(LogWithoutContext)]
#[uses(CanLog<Level, Detail>)]
impl<Level, Detail> LoggerWithContext<Level, Detail> {
    fn log_with_context(&self, level: Level, detail: Detail) {
        Self::log(level, detail)
    }
}
