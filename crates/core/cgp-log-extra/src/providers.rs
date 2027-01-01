use cgp_log::IgnoreLog;
use cgp_macro::cgp_impl;

use crate::{
    CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogFilter, LogFilterComponent, LogSite,
    LogValue,
};

/// Gives an empty set of common fields, for a context without them.
///
/// See
/// [`NoCommonLogFields`](https://contextgeneric.dev/docs/reference/providers/log/no_common_log_fields).
pub struct NoCommonLogFields;

#[cgp_impl(NoCommonLogFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &[];

    fn with_common_log_values<R>(&self, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R {
        f(&[])
    }
}

#[cgp_impl(IgnoreLog)]
impl<Level> LogFilter<Level> {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        false
    }
}

/// Admits every log call, for a context whose logger filters for itself, such as a user's own
/// backend or a library backend wired to recheck.
///
/// See [`EnableLog`](https://contextgeneric.dev/docs/reference/providers/log/enable_log).
pub struct EnableLog;

#[cgp_impl(EnableLog)]
impl<Level> LogFilter<Level> {
    fn log_enabled(_level: &Level, _site: &'static LogSite, _keys: &[&'static str]) -> bool {
        true
    }
}
