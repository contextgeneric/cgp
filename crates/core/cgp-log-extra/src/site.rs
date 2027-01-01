/// What a log call knows at compile time apart from its fields, held in a `static` that the
/// magic macro declares at each call.
///
/// The site holds only constants: a backend that keeps state per call site keys it by the site's
/// address in a map of its own.
///
/// See [`LogEvent`](https://contextgeneric.dev/docs/reference/types/log_event).
#[derive(Debug)]
pub struct LogSite {
    /// The call's target, the module path unless the call names another.
    pub target: &'static str,
    /// The module path of the call.
    pub module_path: &'static str,
    /// The source file of the call.
    pub file: &'static str,
    /// The source line of the call.
    pub line: u32,
}

impl LogSite {
    /// Builds a site from the call's target and location, in a `static` initializer.
    pub const fn new(
        target: &'static str,
        module_path: &'static str,
        file: &'static str,
        line: u32,
    ) -> Self {
        Self {
            target,
            module_path,
            file,
            line,
        }
    }
}
