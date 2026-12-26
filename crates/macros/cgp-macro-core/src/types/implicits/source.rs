use syn::{Expr, Type};

use crate::parse_internal;

/// What an implicit argument's field is read from.
///
/// The bound and the read both follow from one source, so they cannot name different ones.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplicitSource {
    /// The context: the bound is on `Self`, and the read borrows `self`.
    Context,
}

impl ImplicitSource {
    /// The type that has the field.
    pub fn owner(&self) -> syn::Result<Type> {
        match self {
            ImplicitSource::Context => Ok(parse_internal!(Self)),
        }
    }

    /// The expression that the read passes as its receiver.
    pub fn receiver(&self) -> syn::Result<Expr> {
        match self {
            ImplicitSource::Context => Ok(parse_internal!(self)),
        }
    }
}
