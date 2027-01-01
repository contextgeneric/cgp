use core::any::Any;
use core::error::Error;
use core::fmt::{Arguments, Debug, Display, Formatter, Result};
use core::num::{
    NonZeroI8, NonZeroI16, NonZeroI32, NonZeroI64, NonZeroI128, NonZeroIsize, NonZeroU8,
    NonZeroU16, NonZeroU32, NonZeroU64, NonZeroU128, NonZeroUsize, Wrapping,
};

/// A value of a type `cgp-log-extra` does not know, which a backend may recognise by downcasting
/// it and otherwise records through `Display`.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
pub trait LogAny: Any + Display {
    /// The value as `&dyn Any`, for a backend to downcast.
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any + Display> LogAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A field value as one of the value kinds every backend records, or as `Any` for the rest.
///
/// `#[non_exhaustive]` makes a backend in another crate keep a fallback arm, so a variant added
/// later does not break it.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum LogPrimitive<'a> {
    /// A string.
    Str(&'a str),
    /// A signed integer of up to 64 bits.
    I64(i64),
    /// An unsigned integer of up to 64 bits.
    U64(u64),
    /// A signed 128-bit integer.
    I128(i128),
    /// An unsigned 128-bit integer.
    U128(u128),
    /// A floating-point number.
    F64(f64),
    /// A boolean.
    Bool(bool),
    /// A value recorded through its `Display` output.
    Display(&'a dyn Display),
    /// A value recorded through its `Debug` output.
    Debug(&'a dyn Debug),
    /// An error, whose `source` chain a backend can walk.
    Error(&'a (dyn Error + 'static)),
    /// A value of a type `cgp-log-extra` does not know.
    Any(&'a dyn LogAny),
    /// An absent value, such as a `LogOption` holding `None`, for which a backend records nothing.
    Absent,
}

/// Writes the variant and its value. The `Display` and `Any` values lack `Debug`, so they are
/// written through their `Display` output.
impl Debug for LogPrimitive<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Str(value) => f.debug_tuple("Str").field(value).finish(),
            Self::I64(value) => f.debug_tuple("I64").field(value).finish(),
            Self::U64(value) => f.debug_tuple("U64").field(value).finish(),
            Self::I128(value) => f.debug_tuple("I128").field(value).finish(),
            Self::U128(value) => f.debug_tuple("U128").field(value).finish(),
            Self::F64(value) => f.debug_tuple("F64").field(value).finish(),
            Self::Bool(value) => f.debug_tuple("Bool").field(value).finish(),
            Self::Display(value) => f
                .debug_tuple("Display")
                .field(&format_args!("{value}"))
                .finish(),
            Self::Debug(value) => f.debug_tuple("Debug").field(value).finish(),
            Self::Error(value) => f.debug_tuple("Error").field(value).finish(),
            Self::Any(value) => f
                .debug_tuple("Any")
                .field(&format_args!("{value}"))
                .finish(),
            Self::Absent => f.write_str("Absent"),
        }
    }
}

/// A value a log call can record as a field, type-erased behind `&dyn LogValue`.
///
/// Its `Display` supertrait lets a backend record any value as text, such as in the fallback arm
/// that `#[non_exhaustive]` requires of a backend in another crate.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
pub trait LogValue: Display {
    /// The value as one of the kinds every backend records.
    fn log_value(&self) -> LogPrimitive<'_>;
}

impl LogValue for str {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Str(self)
    }
}

#[cfg(feature = "alloc")]
impl LogValue for alloc::string::String {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Str(self)
    }
}

macro_rules! primitive {
    ($variant:ident, $as:ty, $($ty:ty),*) => {
        $(impl LogValue for $ty {
            fn log_value(&self) -> LogPrimitive<'_> {
                LogPrimitive::$variant(*self as $as)
            }
        })*
    };
}

primitive!(U64, u64, u64, u32, u16, u8, usize);
primitive!(I64, i64, i64, i32, i16, i8, isize);
primitive!(U128, u128, u128);
primitive!(I128, i128, i128);
primitive!(F64, f64, f64, f32);

macro_rules! non_zero {
    ($variant:ident, $as:ty, $($ty:ty),*) => {
        $(impl LogValue for $ty {
            fn log_value(&self) -> LogPrimitive<'_> {
                LogPrimitive::$variant(self.get() as $as)
            }
        })*
    };
}

non_zero!(
    U64,
    u64,
    NonZeroU64,
    NonZeroU32,
    NonZeroU16,
    NonZeroU8,
    NonZeroUsize
);
non_zero!(
    I64,
    i64,
    NonZeroI64,
    NonZeroI32,
    NonZeroI16,
    NonZeroI8,
    NonZeroIsize
);
non_zero!(U128, u128, NonZeroU128);
non_zero!(I128, i128, NonZeroI128);

impl LogValue for bool {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Bool(*self)
    }
}

impl LogValue for Arguments<'_> {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Display(self)
    }
}

macro_rules! error {
    ($($ty:ty),*) => {
        $(impl LogValue for $ty {
            fn log_value(&self) -> LogPrimitive<'_> {
                LogPrimitive::Error(self)
            }
        })*
    };
}

error!(
    dyn Error + 'static,
    dyn Error + Send + 'static,
    dyn Error + Sync + 'static,
    dyn Error + Send + Sync + 'static
);

impl<T: LogValue + ?Sized> LogValue for &T {
    fn log_value(&self) -> LogPrimitive<'_> {
        (**self).log_value()
    }
}

impl<T: LogValue + ?Sized> LogValue for &mut T {
    fn log_value(&self) -> LogPrimitive<'_> {
        (**self).log_value()
    }
}

#[cfg(feature = "alloc")]
impl<T: LogValue + ?Sized> LogValue for alloc::boxed::Box<T> {
    fn log_value(&self) -> LogPrimitive<'_> {
        (**self).log_value()
    }
}

impl<T: LogValue> LogValue for Wrapping<T> {
    fn log_value(&self) -> LogPrimitive<'_> {
        self.0.log_value()
    }
}

/// Records a value through `Display`, as `tracing`'s `%value`.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogDisplay<T>(pub T);

impl<T: Display> Display for LogDisplay<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Display::fmt(&self.0, f)
    }
}

impl<T: Display> LogValue for LogDisplay<T> {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Display(&self.0)
    }
}

/// Records a value through `Debug`, as `tracing`'s `?value`.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogDebug<T>(pub T);

/// Writes the `Debug` output, so `LogDebug` meets `LogValue`'s `Display` supertrait.
impl<T: Debug> Display for LogDebug<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Debug::fmt(&self.0, f)
    }
}

impl<T: Debug> LogValue for LogDebug<T> {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Debug(&self.0)
    }
}

/// Records the value it holds, or nothing when it holds `None`, as `tracing` records an
/// `Option`. `Option` itself cannot implement `LogValue`, which requires `Display`.
///
/// See [`LogValue`](https://contextgeneric.dev/docs/reference/traits/log_value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogOption<T>(pub Option<T>);

/// Writes the held value's `Display` output, or nothing for `None`.
impl<T: Display> Display for LogOption<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match &self.0 {
            Some(value) => Display::fmt(value, f),
            None => Ok(()),
        }
    }
}

impl<T: LogValue> LogValue for LogOption<T> {
    fn log_value(&self) -> LogPrimitive<'_> {
        match &self.0 {
            Some(value) => value.log_value(),
            None => LogPrimitive::Absent,
        }
    }
}
