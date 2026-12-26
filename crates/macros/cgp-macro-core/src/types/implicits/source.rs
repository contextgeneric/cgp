use syn::{Expr, Ident, Type};

use crate::parse_internal;
use crate::types::implicits::SourceBorrow;

/// What an implicit argument's field is read from.
///
/// The bound and the read both follow from one source, so they cannot name different ones.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplicitSource {
    /// The context: the bound is on `Self`, and the read borrows `self`.
    Context,
    /// An earlier argument, regular or implicit.
    Argument {
        /// The argument's name, as the attribute writes it, so that errors and editors point there.
        name: Ident,
        /// The type that has the field.
        owner: Type,
        /// How the read borrows the argument.
        borrow: SourceBorrow,
    },
}

impl ImplicitSource {
    /// The type that has the field.
    pub fn owner(&self) -> syn::Result<Type> {
        match self {
            ImplicitSource::Context => Ok(parse_internal!(Self)),
            ImplicitSource::Argument { owner, .. } => Ok(owner.clone()),
        }
    }

    /// The expression that the read passes as its receiver.
    pub fn receiver(&self) -> syn::Result<Expr> {
        match self {
            ImplicitSource::Context => Ok(parse_internal!(self)),
            ImplicitSource::Argument { name, borrow, .. } => Ok(match borrow {
                SourceBorrow::AsIs => parse_internal!(#name),
                SourceBorrow::Ref => parse_internal!(&#name),
                SourceBorrow::Reborrow => parse_internal!(&*#name),
            }),
        }
    }
}
