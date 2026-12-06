use core::fmt::Arguments;

/// TODO: docs
pub struct ArgumentsWithContext<'a, Context> {
    /// TODO: docs
    pub context: &'a Context,
    /// TODO: docs
    pub arguments: Arguments<'a>,
}
