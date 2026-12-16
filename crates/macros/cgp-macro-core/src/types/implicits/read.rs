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
    /// A `&T` argument through a named `FieldGetter`, without a conversion.
    Borrow(Type),
}

/// An argument form that cannot name a getter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GetterRejection {
    /// A mutable form, which would need `MutFieldGetter`.
    Mutable,
    /// A `&str` argument, whose unsized `Value = str` cannot hold.
    Str,
    /// A `&[T]` argument, whose unsized `Value = [T]` cannot hold.
    Slice,
    /// An `Option<&T>` or `Option<&str>` argument, whose read would borrow.
    OptionRef,
    /// An `MRef<'_, T>` argument, whose read would borrow.
    MRef,
}

impl GetterRejection {
    /// The user-facing message for this rejection, spanned on the argument's type.
    pub fn message(self) -> &'static str {
        match self {
            GetterRejection::Mutable => {
                "`#[implicit(...)]` cannot name a getter on a mutable implicit argument; a getter \
                 would need `MutFieldGetter`, which `ChainGetters` lacks; read the field with a \
                 bare `#[implicit]`"
            }
            GetterRejection::Str => {
                "`#[implicit(...)]` cannot name a getter on a `&str` argument; a `FieldGetter`'s \
                 `Value` is `Sized`, so `Value = str` cannot hold; read a `&String` argument instead"
            }
            GetterRejection::Slice => {
                "`#[implicit(...)]` cannot name a getter on a `&[T]` argument; a `FieldGetter`'s \
                 `Value` is `Sized`, so `Value = [T]` cannot hold; read a `&Vec<T>` argument instead"
            }
            GetterRejection::OptionRef => {
                "`#[implicit(...)]` cannot name a getter on an `Option<&...>` argument; without a \
                 conversion the read would be an owned value that borrows from the context, and a \
                 `ValueGetter`'s value cannot borrow; read `&Option<T>` instead"
            }
            GetterRejection::MRef => {
                "`#[implicit(...)]` cannot name a getter on an `MRef` argument; without a \
                 conversion the read would be an owned value that borrows from the context, and a \
                 `ValueGetter`'s value cannot borrow; read `&T` instead"
            }
        }
    }
}

/// Decides how an argument with access form `mode` is read.
///
/// Precondition (assumed from `parse_field_type_with`'s results): `field_mut.is_none()` when `mode`
/// is `Copy` or `MRef`.
/// Postcondition: the result follows the getter table: `Value` for an owned argument, `Borrow` for
/// a `&T` with a getter, `Field` for a bare reference form, and the rejection of every other form
/// with a getter.
pub fn implicit_read(
    getter: Option<Type>,
    mode: &FieldMode,
    field_mut: Option<Mut>,
) -> Result<ImplicitRead, GetterRejection> {
    let Some(getter) = getter else {
        return Ok(match mode {
            FieldMode::Copy => ImplicitRead::Value(parse_quote!(#CopyField)),
            _ => ImplicitRead::Field,
        });
    };

    match (mode, field_mut) {
        (_, Some(_)) => Err(GetterRejection::Mutable),
        (FieldMode::Copy, None) => Ok(ImplicitRead::Value(getter)),
        (FieldMode::Reference, None) => Ok(ImplicitRead::Borrow(getter)),
        (FieldMode::Str, None) => Err(GetterRejection::Str),
        (FieldMode::Slice, None) => Err(GetterRejection::Slice),
        (FieldMode::OptionRef | FieldMode::OptionStr, None) => Err(GetterRejection::OptionRef),
        (FieldMode::MRef, None) => Err(GetterRejection::MRef),
    }
}
