use core::fmt::{self, Arguments, Debug};

/// A formatted error message raised without a context, as in a function without a receiver.
///
/// Never implements `Display` or `core::error::Error`, for the reason
/// [`ArgumentsWithContext`](crate::types::ArgumentsWithContext) gives.
pub struct FormattedArguments<'a> {
    /// The message.
    pub arguments: Arguments<'a>,
}

impl<'a> FormattedArguments<'a> {
    /// A message without a context.
    pub fn new(arguments: Arguments<'a>) -> Self {
        Self { arguments }
    }
}

impl Debug for FormattedArguments<'_> {
    /// Writes the message.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.arguments, f)
    }
}
