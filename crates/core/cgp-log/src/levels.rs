macro_rules! level {
    ($($ty:ident: $doc:literal),* $(,)?) => {
        $(
            #[doc = $doc]
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
            pub struct $ty;
        )*
    };
}

level!(
    LevelTrace: "The TRACE level, as a type that wiring can dispatch on.",
    LevelDebug: "The DEBUG level, as a type that wiring can dispatch on.",
    LevelInfo: "The INFO level, as a type that wiring can dispatch on.",
    LevelWarn: "The WARN level, as a type that wiring can dispatch on.",
    LevelError: "The ERROR level, as a type that wiring can dispatch on.",
);

/// One of the standard levels, chosen at runtime, such as a level read from configuration.
///
/// A context wires one provider for `AnyLogLevel`, so wiring cannot remove it per level at compile
/// time, and the backend filters it at runtime.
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

macro_rules! any_level_from {
    ($($ty:ident => $variant:ident),*) => {
        $(impl From<$ty> for AnyLogLevel {
            fn from(_: $ty) -> Self {
                Self::$variant
            }
        })*
    };
}

any_level_from!(
    LevelTrace => Trace,
    LevelDebug => Debug,
    LevelInfo => Info,
    LevelWarn => Warn,
    LevelError => Error
);
