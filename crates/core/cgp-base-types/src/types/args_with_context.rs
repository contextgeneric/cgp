use core::fmt::Arguments;

/// TODO: docs
pub struct ArgumentsWithContext<'a, Context> {
    /// TODO: docs
    pub context: &'a Context,
    /// TODO: docs
    pub arguments: Arguments<'a>,
}

impl<'a, Context> ArgumentsWithContext<'a, Context> {
    /// TODO: docs
    pub fn new(context: &'a Context, arguments: Arguments<'a>) -> Self {
        Self { context, arguments }
    }
}
