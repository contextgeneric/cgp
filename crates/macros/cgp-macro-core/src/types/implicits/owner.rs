use syn::visit::{self, Visit};
use syn::{
    Lifetime, ParenthesizedGenericArguments, Type, TypeBareFn, TypeImplTrait, TypeReference,
};

use crate::functions::{try_parse_mref, try_parse_option_ref};

/// How a read borrows its source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceBorrow {
    /// `foo`, for a `&Foo`.
    AsIs,
    /// `&foo`, for a `Foo`.
    Ref,
    /// `&*foo`, for a `&mut Foo`.
    Reborrow,
}

/// Why a declared type cannot be a source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwnerError {
    /// A `&str`, which has no fields.
    Str,
    /// A `&[T]`, which has no fields.
    Slice,
    /// A `&dyn Trait`, which has no fields.
    TraitObject,
    /// An `Option<&T>`, which may hold no value to read from.
    OptionRef,
    /// An `MRef<'_, T>`, whose value may be borrowed or owned.
    MRef,
    /// A type that holds an `impl Trait`, which a `where` clause cannot name.
    ImplTrait,
    /// A type that leaves out a lifetime, which a `where` clause cannot infer.
    ElidedLifetime,
}

impl OwnerError {
    /// The user-facing message for this error, spanned on the source's name in the attribute.
    pub fn message(self) -> &'static str {
        match self {
            OwnerError::Str => {
                "a `&str` cannot be the source of an implicit argument, since it has no fields; a \
                 source is a `T`, a `&T`, or a `&mut T` whose type has the field"
            }
            OwnerError::Slice => {
                "a slice cannot be the source of an implicit argument, since it has no fields; a \
                 source is a `T`, a `&T`, or a `&mut T` whose type has the field"
            }
            OwnerError::TraitObject => {
                "a trait object cannot be the source of an implicit argument, since it has no \
                 fields; a source is a `T`, a `&T`, or a `&mut T` whose type has the field"
            }
            OwnerError::OptionRef => {
                "an `Option<&T>` cannot be the source of an implicit argument, since it may hold \
                 no value to read from; take a `&T`, or match the option in the body"
            }
            OwnerError::MRef => {
                "an `MRef` cannot be the source of an implicit argument; take a `&T` instead"
            }
            OwnerError::ImplTrait => {
                "the source's type holds an `impl Trait`, which the `where` clause of the impl \
                 cannot name; name the type with a generic parameter instead"
            }
            OwnerError::ElidedLifetime => {
                "the source's type leaves out a lifetime, which the `where` clause of the impl \
                 cannot infer; name the lifetime, as in `&Request<'a>`"
            }
        }
    }
}

/// The type that has the field, and the borrow of the read, for a source declared as `ty`.
///
/// Postcondition: for a `ty` of the form `&T`, `&mut T`, or any other `T`, the borrow is `AsIs`,
/// `Reborrow`, or `Ref`, and the owner is `T`. The result is an error instead when `T` is a `str`,
/// a slice, a trait object, an `Option<&U>`, or an `MRef<'_, U>`, and otherwise when `T` holds an
/// `impl Trait` or, as the last check, leaves out a lifetime. A lifetime left out inside an `fn` or
/// `Fn` type does not count, since that type binds it.
pub fn owner_of(ty: &Type) -> Result<(Type, SourceBorrow), OwnerError> {
    let (owner, borrow) = match ungrouped(ty) {
        Type::Reference(reference) if reference.mutability.is_some() => {
            (ungrouped(&reference.elem), SourceBorrow::Reborrow)
        }
        Type::Reference(reference) => (ungrouped(&reference.elem), SourceBorrow::AsIs),
        ty => (ty, SourceBorrow::Ref),
    };

    match owner {
        Type::Slice(_) => return Err(OwnerError::Slice),
        Type::TraitObject(_) => return Err(OwnerError::TraitObject),
        Type::Path(path) if path.path.is_ident("str") => return Err(OwnerError::Str),
        Type::Path(path) if try_parse_option_ref(path).is_some() => {
            return Err(OwnerError::OptionRef);
        }
        Type::Path(path) if try_parse_mref(path).is_some() => return Err(OwnerError::MRef),
        _ => {}
    }

    let mut unnameable = UnnameableParts::default();
    unnameable.visit_type(owner);

    if unnameable.impl_trait {
        Err(OwnerError::ImplTrait)
    } else if unnameable.elided_lifetime {
        Err(OwnerError::ElidedLifetime)
    } else {
        Ok((owner.clone(), borrow))
    }
}

/// The type inside any parentheses, as `dyn Foo + Send` in `&(dyn Foo + Send)`.
fn ungrouped(ty: &Type) -> &Type {
    match ty {
        Type::Paren(paren) => ungrouped(&paren.elem),
        Type::Group(group) => ungrouped(&group.elem),
        ty => ty,
    }
}

/// The parts of a type that an argument may have and a `where` clause may not.
#[derive(Default)]
struct UnnameableParts {
    impl_trait: bool,
    elided_lifetime: bool,
}

impl<'ast> Visit<'ast> for UnnameableParts {
    fn visit_type_impl_trait(&mut self, _node: &'ast TypeImplTrait) {
        self.impl_trait = true;
    }

    fn visit_type_reference(&mut self, node: &'ast TypeReference) {
        self.elided_lifetime |= node.lifetime.is_none();
        visit::visit_type_reference(self, node);
    }

    fn visit_lifetime(&mut self, lifetime: &'ast Lifetime) {
        self.elided_lifetime |= lifetime.ident == "_";
    }

    fn visit_type_bare_fn(&mut self, _node: &'ast TypeBareFn) {}

    fn visit_parenthesized_generic_arguments(
        &mut self,
        _node: &'ast ParenthesizedGenericArguments,
    ) {
    }
}
