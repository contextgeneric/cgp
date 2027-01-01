use core::fmt::{self, Arguments, Debug};

/// A formatted error message, which a `#[handle_error]` magic method raises or wraps with.
///
/// Never implements `Display` or `core::error::Error`: it is declared
/// [`IsUnimplemented`](crate::types::IsUnimplemented) for
/// [`ErrorImplKind`](crate::traits::ErrorImplKind) and
/// [`DisplayImplKind`](crate::traits::DisplayImplKind), so an impl of `Display` or `Error` for it
/// would make those declarations overlap the kind traits' blanket impls.
///
/// See [`FormattedArguments`](https://contextgeneric.dev/docs/reference/types/formatted_arguments).
pub struct FormattedArguments<'a> {
    /// The message.
    pub arguments: Arguments<'a>,
}

impl<'a> FormattedArguments<'a> {
    /// Takes the message that `format_args!` gives.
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
