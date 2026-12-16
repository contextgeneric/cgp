use syn::token::Mut;
use syn::{Type, parse_quote};

use crate::exports::CopyField;
use crate::types::getter::FieldMode;

/// How an `#[implicit]` argument is read; its predicate and its binding both follow from it.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplicitRead {
    /// A bare reference form: today's `HasField` bound and conversion.
    Field,
    /// An owned argument through a `ValueGetter`: the named getter, or `CopyField` when bare.
    Value(Type),
}

/// Decides how an argument with access form `mode` is read.
///
/// Precondition (assumed from `parse_field_type_with`'s results): `field_mut.is_none()` when `mode`
/// is `Copy` or `MRef`.
/// Postcondition: an owned argument is a `Value` through `CopyField`, and every reference form is
/// `Field`.
pub fn implicit_read(mode: &FieldMode, _field_mut: Option<Mut>) -> ImplicitRead {
    match mode {
        FieldMode::Copy => ImplicitRead::Value(parse_quote!(#CopyField)),
        FieldMode::Reference
        | FieldMode::OptionRef
        | FieldMode::OptionStr
        | FieldMode::MRef
        | FieldMode::Str
        | FieldMode::Slice => ImplicitRead::Field,
    }
}
