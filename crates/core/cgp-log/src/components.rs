use cgp::component::DefaultNamespace;
use cgp_macro::cgp_component;

/// The component that records a log call's detail at a level, dispatching on the level type and
/// the detail type to the provider the context wires.
///
/// `log` lacks a receiver, so it serves a log call in a function without one. A call with a
/// receiver logs through [`CanLogWithContext`] instead. Its path in `DefaultNamespace` is
/// `@cgp.core.log.logger`.
///
/// Property (assumed from the libraries' own entry points): for all calls made after the filter's
/// `log_enabled` (in `cgp-log-extra`) returned `true` at the same level and site, `log` records
/// only what the backend's own filters admit; a backend configured to recheck keeps this without
/// the `log_enabled` call.
///
/// See [`CanLog`](https://contextgeneric.dev/docs/reference/components/can_log).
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
///
/// See
/// [`CanLogWithContext`](https://contextgeneric.dev/docs/reference/components/can_log_with_context).
#[cgp_component(LoggerWithContext)]
#[prefix(@cgp.core.log.logger in DefaultNamespace)]
pub trait CanLogWithContext<Level, Detail> {
    /// Records `detail` at `level`, with `self` as the calling context.
    fn log_with_context(&self, level: Level, detail: Detail);
}
