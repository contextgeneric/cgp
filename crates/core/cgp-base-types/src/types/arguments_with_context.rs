use core::fmt::{self, Arguments, Debug};

/// A formatted error message raised by a context, carrying a reference to that context so a raiser
/// can add details from it.
///
/// Never implements `Display` or `core::error::Error`: it is declared
/// [`IsUnimplemented`](crate::types::IsUnimplemented) for
/// [`ErrorImplKind`](crate::traits::ErrorImplKind) and
/// [`DisplayImplKind`](crate::traits::DisplayImplKind), so an impl of `Display` or `Error` for it
/// would make those declarations overlap the kind traits' blanket impls.
pub struct ArgumentsWithContext<'a, Context: ?Sized> {
    /// The context that raised the message.
    pub context: &'a Context,
    /// The message.
    pub arguments: Arguments<'a>,
}

impl<'a, Context: ?Sized> ArgumentsWithContext<'a, Context> {
    /// A message raised by `context`.
    pub fn new(context: &'a Context, arguments: Arguments<'a>) -> Self {
        Self { context, arguments }
    }
}

impl<Context: ?Sized> Debug for ArgumentsWithContext<'_, Context> {
    /// Writes the message, without the context.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.arguments, f)
    }
}
