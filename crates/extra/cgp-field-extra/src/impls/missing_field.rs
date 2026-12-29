use core::error::Error;
use core::fmt::{self, Display, Formatter};

/// The error of [`finalize_optional`](super::FinalizeOptional::finalize_optional): a field that an
/// optional build left unset. A context can wire a raiser for it alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MissingField {
    /// The field's name, as the record declares it.
    pub name: &'static str,
}

impl Display for MissingField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "missing field: {}", self.name)
    }
}

impl Error for MissingField {}
