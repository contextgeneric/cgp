use syn::Type;

use crate::types::implicits::FieldRead;

/// What an implicit argument requires of the type that has its field.
///
/// Two arguments with equal bounds need the same predicate, however each one reads its source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImplicitBound {
    /// The type that has the field.
    pub owner: Type,
    /// The field, and how it is read.
    pub field: FieldRead,
}
