use syn::token::Mut;

use crate::types::getter::FieldMode;

/// How an `#[implicit]` argument is read; its predicate and its binding both follow from it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplicitRead {
    /// A bare reference form: today's `HasField` bound and conversion.
    Field,
}

/// Decides how an argument with access form `mode` is read.
///
/// Precondition (assumed from `parse_field_type_with`'s results): `field_mut.is_none()` when `mode`
/// is `Copy` or `MRef`.
/// Postcondition: every existing form is read as `Field` in this step; the owned form keeps its
/// `Clone::clone` read until the owned-read step.
pub fn implicit_read(mode: &FieldMode, _field_mut: Option<Mut>) -> ImplicitRead {
    match mode {
        FieldMode::Reference
        | FieldMode::OptionRef
        | FieldMode::OptionStr
        | FieldMode::MRef
        | FieldMode::Str
        | FieldMode::Copy
        | FieldMode::Slice => ImplicitRead::Field,
    }
}
