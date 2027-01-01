use core::fmt::{Debug, Formatter, Result};

use crate::LogValue;

/// The keys and values of a log call's fields, in one order.
///
/// Invariant: `self.keys.len() == self.values.len()`; `new` establishes it, and every route leaves
/// both slices unchanged afterwards.
///
/// See [`LogEvent`](https://contextgeneric.dev/docs/reference/types/log_event).
#[derive(Clone, Copy)]
pub struct LogFields<'a> {
    keys: &'a [&'static str],
    values: &'a [&'a dyn LogValue],
}

impl<'a> LogFields<'a> {
    /// Pairs the keys with the values, which the arrays' common length makes equal in number.
    pub const fn new<const LEN: usize>(
        keys: &'a [&'static str; LEN],
        values: &'a [&'a dyn LogValue; LEN],
    ) -> Self {
        Self { keys, values }
    }

    /// The field keys, as long as [`values`](Self::values).
    pub fn keys(&self) -> &'a [&'static str] {
        self.keys
    }

    /// The field values, as long as [`keys`](Self::keys).
    pub fn values(&self) -> &'a [&'a dyn LogValue] {
        self.values
    }
}

/// Writes the fields as a map from each key to its value's `LogPrimitive`.
impl Debug for LogFields<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_map()
            .entries(
                self.keys
                    .iter()
                    .zip(self.values.iter().map(|value| value.log_value())),
            )
            .finish()
    }
}
