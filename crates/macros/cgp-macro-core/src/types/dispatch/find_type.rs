use syn::visit::{self, Visit};
use syn::{Ident, Type, TypePath};

use crate::types::dispatch::DispatchTarget;

/// A place where a dispatched trait names its dispatched type outside the dispatched value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchedTypeUse {
    /// The dispatched type itself: the type parameter `P`, a path that starts with it such as
    /// `P::Item`, or `Self` under receiver dispatch.
    Dispatched(Type),
    /// Under receiver dispatch, an associated type of a supertrait projected on `Self` by hand,
    /// such as `Self::Error` or `<Self as HasErrorType>::Error`, whose equality among the payloads
    /// only a `#[use_type]` import on a component can require.
    HandWrittenSelfType(Type),
}

/// The first use of the dispatched type in `ty`, at any depth, or `None`.
///
/// Postcondition: for a `TypeParam(P)` target, the result is `Some(Dispatched(t))` exactly when
/// `ty` contains a path type `t` without a leading `::` whose first segment is `P`. For the
/// `Receiver` target, it is `Some(Dispatched(t))` for the type `Self` alone, `Some(
/// HandWrittenSelfType(t))` for `Self::X` or `<Self as Tr>::X` whose `X` is not in
/// `own_associated_types`, and `None` when every use of `Self` projects one of the trait's own
/// associated types.
pub fn find_dispatched_type(
    ty: &Type,
    target: &DispatchTarget,
    own_associated_types: &[Ident],
) -> Option<DispatchedTypeUse> {
    let mut finder = DispatchedTypeFinder {
        target,
        own_associated_types,
        found: None,
    };
    finder.visit_type(ty);
    finder.found
}

struct DispatchedTypeFinder<'a> {
    target: &'a DispatchTarget,
    own_associated_types: &'a [Ident],
    found: Option<DispatchedTypeUse>,
}

impl DispatchedTypeFinder<'_> {
    /// Classifies one path type, or returns `None` when it is not a use to report.
    fn classify(&self, type_path: &TypePath) -> Option<DispatchedTypeUse> {
        let ty = Type::Path(type_path.clone());

        match self.target {
            DispatchTarget::TypeParam(param) => {
                let starts_with_param = type_path.qself.is_none()
                    && type_path.path.leading_colon.is_none()
                    && type_path
                        .path
                        .segments
                        .first()
                        .is_some_and(|s| &s.ident == param);

                starts_with_param.then_some(DispatchedTypeUse::Dispatched(ty))
            }
            DispatchTarget::Receiver => {
                if let Some(qself) = &type_path.qself {
                    let projects_self = matches!(&*qself.ty, Type::Path(inner)
                        if inner.qself.is_none() && inner.path.is_ident("Self"));
                    let associated = type_path.path.segments.last().map(|s| &s.ident);

                    return match (projects_self, associated) {
                        (true, Some(ident)) if !self.own_associated_types.contains(ident) => {
                            Some(DispatchedTypeUse::HandWrittenSelfType(ty))
                        }
                        _ => None,
                    };
                }

                let mut segments = type_path.path.segments.iter();
                let starts_with_self = type_path.path.leading_colon.is_none()
                    && segments.next().is_some_and(|s| s.ident == "Self");

                if !starts_with_self {
                    return None;
                }

                match segments.next() {
                    None => Some(DispatchedTypeUse::Dispatched(ty)),
                    Some(segment) if self.own_associated_types.contains(&segment.ident) => None,
                    Some(_) => Some(DispatchedTypeUse::HandWrittenSelfType(ty)),
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for DispatchedTypeFinder<'_> {
    fn visit_type_path(&mut self, type_path: &'ast TypePath) {
        if self.found.is_some() {
            return;
        }

        if let Some(found) = self.classify(type_path) {
            self.found = Some(found);
            return;
        }

        // A projection `<Self as Tr>::Own` that `classify` accepted names `Self` only as the
        // projected type, so only the path's own generic arguments are visited further.
        if matches!(self.target, DispatchTarget::Receiver)
            && type_path.qself.as_ref().is_some_and(|qself| {
                matches!(&*qself.ty,
                Type::Path(inner) if inner.qself.is_none() && inner.path.is_ident("Self"))
            })
        {
            visit::visit_path(self, &type_path.path);
            return;
        }

        visit::visit_type_path(self, type_path);
    }
}

/// An associated type projected on `Self`: `Self::X`, or `<Self as Tr>::X` with the trait `Tr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelfProjection<'a> {
    /// The trait's name for `<Self as Tr>::X`, its path's last segment, or `None` for `Self::X`.
    pub trait_ident: Option<&'a Ident>,
    /// The associated type's name, `X`.
    pub assoc_ident: &'a Ident,
}

/// The associated type that `type_path` projects on `Self`, or `None` for any other path.
///
/// Postcondition: `Some` exactly when `type_path` is `Self::X`, without a leading `::`, or
/// `<Self as Tr>::X` whose path ends at `X`.
pub fn self_projection(type_path: &TypePath) -> Option<SelfProjection<'_>> {
    let segments = &type_path.path.segments;

    match &type_path.qself {
        None if type_path.path.leading_colon.is_none()
            && segments.len() == 2
            && segments[0].ident == "Self" =>
        {
            Some(SelfProjection {
                trait_ident: None,
                assoc_ident: &segments[1].ident,
            })
        }
        Some(qself)
            if matches!(&*qself.ty, Type::Path(inner)
                if inner.qself.is_none() && inner.path.is_ident("Self"))
                && qself.position >= 1
                && qself.position + 1 == segments.len() =>
        {
            Some(SelfProjection {
                trait_ident: Some(&segments[qself.position - 1].ident),
                assoc_ident: &segments[qself.position].ident,
            })
        }
        _ => None,
    }
}
