use core::error::Error;
use core::fmt::{self, Display, Formatter};

/// The error of [`finalize_optional`](super::FinalizeOptional::finalize_optional): a field that an
/// optional build left unset. A context can wire a raiser for it alone.
///
/// The type is `#[non_exhaustive]`, so a field added later does not break another crate. Such a
/// crate builds the value with [`new`](Self::new), and matches it with a `..`.
///
/// See
/// [`FinalizeOptional`](https://contextgeneric.dev/docs/reference/traits/optional/finalize_optional).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct MissingField {
    /// The field's name, as the record declares it.
    pub name: &'static str,
}

impl MissingField {
    /// The error for the field called `name`.
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
}

impl Display for MissingField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "missing field: {}", self.name)
    }
}

impl Error for MissingField {}
