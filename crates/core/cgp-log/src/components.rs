use cgp::component::DefaultNamespace;
use cgp_macro::cgp_component;

use crate::{LogSite, LogValue};

/// The component that records a log call's detail at a level, dispatching on the level type and
/// the detail type to the provider the context wires.
///
/// `log` lacks a receiver, so it serves a log call in a function without one. A call with a
/// receiver logs through [`CanLogWithContext`] instead. Its path in `DefaultNamespace` is
/// `@cgp.core.log.logger`.
///
/// Property (assumed from the libraries' own entry points): for all calls made after
/// `log_enabled` returned `true` at the same level and site, `log` records only what the
/// backend's own filters admit; a backend configured to recheck keeps this without the
/// `log_enabled` call.
#[cgp_component(Logger)]
#[prefix(@cgp.core.log.logger in DefaultNamespace)]
pub trait CanLog<Level, Detail> {
    /// Records `detail` at `level`.
    fn log(level: Level, detail: Detail);
}

/// The component that records a log call's detail at a level for a call with a receiver, giving
/// the provider the context to read from, such as for its common fields.
///
/// A provider that needs the context implements this component alone, so a function without a
/// receiver, which logs through [`CanLog`], cannot reach it. Its path in `DefaultNamespace` is
/// `@cgp.core.log.logger`, beside `CanLog`.
///
/// Property (assumed from the libraries' own entry points): the law of [`CanLog`], for
/// `log_with_context` in place of `log`.
#[cgp_component(LoggerWithContext)]
#[prefix(@cgp.core.log.logger in DefaultNamespace)]
pub trait CanLogWithContext<Level, Detail> {
    /// Records `detail` at `level`, with `self` as the calling context.
    fn log_with_context(&self, level: Level, detail: Detail);
}

/// The component that answers whether a log call would be recorded, before the call evaluates its
/// fields and message.
///
/// Property (assumed from the libraries' filters): for one provider and one filter state, if
/// `log_enabled(level, site, keys)` returns `false`, then `log` or `log_with_context` at that level
/// and site records nothing.
///
/// Its path in `DefaultNamespace` is `@cgp.core.log.filter`.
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
