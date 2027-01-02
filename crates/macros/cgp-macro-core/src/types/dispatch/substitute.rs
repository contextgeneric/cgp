use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    GenericParam, Generics, Ident, PredicateType, TraitBoundModifier, Type, TypeParamBound,
    TypePath, WherePredicate,
};

use crate::types::dispatch::{DispatchTarget, DispatchedTypeUse, find_dispatched_type};

/// The trait's bounds that involve the dispatched type parameter `param`, rewritten for a
/// variant's payload `replacement`, for the walk's `Either` impl.
///
/// Postcondition: one predicate for each bound on `param` in `generics`' parameter list, as
/// `replacement: Bounds`, followed by each predicate of the `where` clause that mentions `param`
/// in its bounded type or its bounds, with every path that starts with `param` rewritten to
/// start with `replacement`, in source order; predicates that do not mention `param` are left
/// out, and so is each `?Sized`, which requires nothing of a payload.
pub fn dispatched_bounds(
    generics: &Generics,
    param: &Ident,
    replacement: &Type,
) -> Vec<WherePredicate> {
    let target = DispatchTarget::TypeParam(param.clone());
    let mut predicates = Vec::new();

    for generic_param in &generics.params {
        if let GenericParam::Type(type_param) = generic_param
            && &type_param.ident == param
            && !type_param.bounds.is_empty()
        {
            predicates.push(WherePredicate::Type(PredicateType {
                lifetimes: None,
                bounded_ty: Type::Path(syn::parse_quote!(#param)),
                colon_token: Default::default(),
                bounds: type_param.bounds.clone(),
            }));
        }
    }

    if let Some(where_clause) = &generics.where_clause {
        for predicate in &where_clause.predicates {
            if where_predicate_mentions(predicate, &target) {
                predicates.push(predicate.clone());
            }
        }
    }

    let mut replacer = ReplaceTypeParam { param, replacement };

    for predicate in &mut predicates {
        replacer.visit_where_predicate_mut(predicate);

        if let WherePredicate::Type(predicate) = predicate {
            let bounds = core::mem::take(&mut predicate.bounds);
            predicate.bounds = bounds
                .into_iter()
                .filter(|bound| !is_relaxed(bound))
                .collect();
        }
    }

    predicates
        .retain(|predicate| !matches!(predicate, WherePredicate::Type(ty) if ty.bounds.is_empty()));

    predicates
}

/// Whether `bound` is a relaxed one, as `?Sized`.
pub fn is_relaxed(bound: &TypeParamBound) -> bool {
    matches!(bound, TypeParamBound::Trait(bound)
        if matches!(bound.modifier, TraitBoundModifier::Maybe(_)))
}

/// The part of `predicate` that every walk item can state, since no walk item has the dispatched
/// type.
///
/// Postcondition: the bounds of `predicate` that do not name the dispatched type, in order, or
/// `None` when the bounded type names it or no such bound is left; a lifetime predicate unchanged.
pub fn undispatched_part(
    predicate: &WherePredicate,
    target: &DispatchTarget,
) -> Option<WherePredicate> {
    let WherePredicate::Type(predicate) = predicate else {
        return Some(predicate.clone());
    };

    if find_dispatched_type(&predicate.bounded_ty, target, &[]).is_some() {
        return None;
    }

    let bounds: Punctuated<_, _> = predicate
        .bounds
        .iter()
        .filter(|bound| !bound_mentions(bound, target))
        .cloned()
        .collect();

    (!bounds.is_empty()).then(|| {
        WherePredicate::Type(PredicateType {
            bounds,
            ..predicate.clone()
        })
    })
}

/// Whether a `where` predicate names the dispatched type in its bounded type or its bounds; a
/// lifetime predicate never does.
pub fn where_predicate_mentions(predicate: &WherePredicate, target: &DispatchTarget) -> bool {
    match predicate {
        WherePredicate::Type(predicate) => {
            find_dispatched_type(&predicate.bounded_ty, target, &[]).is_some()
                || predicate
                    .bounds
                    .iter()
                    .any(|bound| bound_mentions(bound, target))
        }
        _ => false,
    }
}

/// Whether `bound` names the dispatched type, as `P` in `Into<P>`.
pub fn bound_mentions(bound: &TypeParamBound, target: &DispatchTarget) -> bool {
    first_use_in_bounds([bound], target, &[]).is_some()
}

/// The first use of the dispatched type in `bounds`, with the same classification as
/// [`find_dispatched_type`].
pub fn first_use_in_bounds<'a>(
    bounds: impl IntoIterator<Item = &'a TypeParamBound>,
    target: &DispatchTarget,
    own_associated_types: &[Ident],
) -> Option<DispatchedTypeUse> {
    let mut collector = TypeCollector { types: Vec::new() };

    for bound in bounds {
        syn::visit::Visit::visit_type_param_bound(&mut collector, bound);
    }

    collector
        .types
        .iter()
        .find_map(|ty| find_dispatched_type(ty, target, own_associated_types))
}

/// Collects the outermost types inside a bound, such as `P` in `Into<P>`.
struct TypeCollector {
    types: Vec<Type>,
}

impl<'ast> syn::visit::Visit<'ast> for TypeCollector {
    fn visit_type(&mut self, ty: &'ast Type) {
        self.types.push(ty.clone());
    }
}

/// `bound` with every path that starts with the type parameter `param` rewritten to start with
/// `replacement`.
pub fn rename_type_param(
    mut bound: TypeParamBound,
    param: &Ident,
    replacement: &Type,
) -> TypeParamBound {
    ReplaceTypeParam { param, replacement }.visit_type_param_bound_mut(&mut bound);
    bound
}

/// Rewrites every path type that starts with `param` to start with `replacement`.
struct ReplaceTypeParam<'a> {
    param: &'a Ident,
    replacement: &'a Type,
}

impl VisitMut for ReplaceTypeParam<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(TypePath { qself: None, path }) = ty
            && path.leading_colon.is_none()
            && path
                .segments
                .first()
                .is_some_and(|s| &s.ident == self.param)
        {
            let replacement = self.replacement;

            let rest: Punctuated<_, syn::token::PathSep> =
                path.segments.iter().skip(1).cloned().collect();

            *ty = match replacement {
                _ if rest.is_empty() => replacement.clone(),
                // A plain path such as a type parameter keeps the form `Value::Item`.
                Type::Path(TypePath {
                    qself: None,
                    path: replacement_path,
                }) => syn::parse_quote!(#replacement_path::#rest),
                _ => syn::parse_quote!(<#replacement>::#rest),
            };

            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}
