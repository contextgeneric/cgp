use core::fmt::Arguments;

use crate::{LogFields, LogSite};

/// The detail of a log call written with a magic macro in a function without a receiver.
#[derive(Debug)]
pub struct LogEvent<'a> {
    /// The call's target and location.
    pub site: &'static LogSite,
    /// The call's message, unformatted.
    pub message: Arguments<'a>,
    /// The call's fields.
    pub fields: LogFields<'a>,
}

/// The detail of a log call written with a magic macro in a function with a receiver, carrying a
/// reference to that context so a provider can read from it.
#[derive(Debug)]
pub struct LogEventWithContext<'a, Context: ?Sized> {
    /// The context the function was called on.
    pub context: &'a Context,
    /// The call's site, message, and fields.
    pub event: LogEvent<'a>,
}
