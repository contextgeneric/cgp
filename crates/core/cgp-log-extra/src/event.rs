use core::fmt::Arguments;

use crate::{LogFields, LogSite};

/// The detail of a log call written with a magic macro, which `CanLog` and `CanLogWithContext`
/// receive with the call's level.
///
/// See [`LogEvent`](https://contextgeneric.dev/docs/reference/types/log_event).
#[derive(Debug)]
pub struct LogEvent<'a> {
    /// The call's target and location.
    pub site: &'static LogSite,
    /// The call's message, unformatted.
    pub message: Arguments<'a>,
    /// The call's fields.
    pub fields: LogFields<'a>,
}
