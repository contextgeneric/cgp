/// The TRACE level, as a type that wiring can dispatch on.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelTrace;

/// The DEBUG level, as a type that wiring can dispatch on.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelDebug;

/// The INFO level, as a type that wiring can dispatch on.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelInfo;

/// The WARN level, as a type that wiring can dispatch on.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelWarn;

/// The ERROR level, as a type that wiring can dispatch on.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelError;

/// One of the standard levels, chosen at runtime, such as a level read from configuration.
///
/// A context wires one provider for `AnyLogLevel`, so wiring cannot remove it per level at compile
/// time, and the backend filters it at runtime.
///
/// The derived order puts `Trace` lowest and `Error` highest, since the variants are declared from
/// the least to the most severe. `log::Level` and `tracing::Level` order their levels the other
/// way, with the more verbose level greater.
///
/// See [the log levels](https://contextgeneric.dev/docs/reference/types/log_levels).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnyLogLevel {
    /// The TRACE level.
    Trace,
    /// The DEBUG level.
    Debug,
    /// The INFO level.
    Info,
    /// The WARN level.
    Warn,
    /// The ERROR level.
    Error,
}

impl From<LevelTrace> for AnyLogLevel {
    fn from(_: LevelTrace) -> Self {
        Self::Trace
    }
}

impl From<LevelDebug> for AnyLogLevel {
    fn from(_: LevelDebug) -> Self {
        Self::Debug
    }
}

impl From<LevelInfo> for AnyLogLevel {
    fn from(_: LevelInfo) -> Self {
        Self::Info
    }
}

impl From<LevelWarn> for AnyLogLevel {
    fn from(_: LevelWarn) -> Self {
        Self::Warn
    }
}

impl From<LevelError> for AnyLogLevel {
    fn from(_: LevelError) -> Self {
        Self::Error
    }
}
