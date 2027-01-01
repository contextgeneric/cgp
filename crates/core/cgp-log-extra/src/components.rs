use cgp::component::DefaultNamespace;
use cgp_macro::cgp_component;

use crate::{LogSite, LogValue};

/// The component that answers whether a log call would be recorded, before the call evaluates its
/// fields and message.
///
/// Property (assumed from the libraries' filters): for one provider and one filter state, if
/// `log_enabled(level, site, keys)` returns `false`, then `log` or `log_with_context` at that level
/// and site records nothing.
///
/// Its path in `DefaultNamespace` is `@cgp.core.log.filter`.
///
/// See [`CanFilterLog`](https://contextgeneric.dev/docs/reference/components/can_filter_log).
#[cgp_component(LogFilter)]
#[prefix(@cgp.core.log.filter in DefaultNamespace)]
pub trait CanFilterLog<Level> {
    /// Answers whether a call at `level` and `site`, with the field keys `keys`, is wanted.
    ///
    /// Precondition: every call at `site` passes the same `keys`, as the magic macros do.
    fn log_enabled(level: &Level, site: &'static LogSite, keys: &[&'static str]) -> bool;
}

/// The component that gives the fields a context adds to every log call made with a receiver,
/// such as a request ID.
///
/// A backend names `COMMON_LOG_KEYS` without a context value, and asks for the values from a call
/// with a receiver. Its path in `DefaultNamespace` is `@cgp.core.log.fields`.
///
/// See
/// [`HasCommonLogFields`](https://contextgeneric.dev/docs/reference/components/has_common_log_fields).
#[cgp_component(CommonLogFieldsGetter)]
#[prefix(@cgp.core.log.fields in DefaultNamespace)]
pub trait HasCommonLogFields {
    /// The keys of the common fields, in the order the values come.
    const COMMON_LOG_KEYS: &'static [&'static str];

    /// Calls `f` with the values of the common fields and returns its result.
    ///
    /// Postcondition (of every implementation): `with_common_log_values` returns what `f`
    /// returns, having called it with one value per key in `COMMON_LOG_KEYS`, in that order;
    /// `FnOnce` lets it call `f` at most once, and the result it must return makes it call `f`
    /// unless it panics or never returns.
    fn with_common_log_values<R>(&self, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R;
}
