use cgp_macro::cgp_impl;

use crate::{CanLog, Logger, LoggerComponent, LoggerWithContext, LoggerWithContextComponent};

/// Discards every log call. Both its loggers do nothing, and its filter, implemented in
/// `cgp-log-extra`, answers `false`.
///
/// With a level's filter wired to it, a call at that level never runs, and neither do the
/// expressions of its fields. An optimized build leaves the call's code out. A build without
/// optimization can still hold it, the text of the message included.
///
/// See [`IgnoreLog`](https://contextgeneric.dev/docs/reference/providers/log/ignore_log).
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
///
/// See
/// [`LogWithoutContext`](https://contextgeneric.dev/docs/reference/providers/log/log_without_context).
pub struct LogWithoutContext;

#[cgp_impl(LogWithoutContext)]
#[uses(CanLog<Level, Detail>)]
impl<Level, Detail> LoggerWithContext<Level, Detail> {
    fn log_with_context(&self, level: Level, detail: Detail) {
        Self::log(level, detail)
    }
}
