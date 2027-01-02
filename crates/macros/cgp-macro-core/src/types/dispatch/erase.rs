use syn::punctuated::Punctuated;
use syn::token::{Comma, Plus};
use syn::{GenericParam, Generics, Ident, PredicateType, Type, TypeParamBound, WherePredicate};

use crate::functions::ungrouped;
use crate::types::dispatch::{
    DispatchTarget, bounds_to_where_clause, is_relaxed, rename_type_param, undispatched_part,
};

/// The generics of a trait without its dispatched type parameter.
pub struct ErasedGenerics {
    /// The other parameters, with every bound that does not name the dispatched one.
    pub generics: Generics,
    /// The bounds of the dispatched parameter itself, as supertraits.
    pub supertraits: Punctuated<TypeParamBound, Plus>,
}

/// Takes the dispatched type parameter `param` out of `generics`, for a trait that the dispatched
/// value itself implements.
///
/// Postcondition: `supertraits` holds each bound on `param`, in order, without `?Sized` and with
/// `param` as `Self`; `generics` holds the other parameters, and in its `where` clause each other
/// bound whose bounded type and bound do not name `param`. A predicate on a type built from
/// `param`, and a higher-ranked one on `param`, as `for<'a> V: Trait<'a>`, are in neither.
pub fn erase_dispatched_param(generics: &Generics, param: &Ident) -> ErasedGenerics {
    let target = DispatchTarget::TypeParam(param.clone());
    let this: Type = syn::parse_quote!(Self);

    let mut erased = bounds_to_where_clause(generics);
    let predicates = erased.where_clause.take().map(|clause| clause.predicates);

    erased.params = erased
        .params
        .into_iter()
        .filter(|other| !matches!(other, GenericParam::Type(other) if &other.ident == param))
        .collect();

    let mut supertraits = Punctuated::new();
    let mut kept: Punctuated<WherePredicate, Comma> = Punctuated::new();

    for predicate in predicates.into_iter().flatten() {
        match predicate {
            WherePredicate::Type(predicate)
                if predicate.lifetimes.is_none() && is_type_param(&predicate.bounded_ty, param) =>
            {
                supertraits.extend(
                    predicate
                        .bounds
                        .into_iter()
                        .filter(|bound| !is_relaxed(bound))
                        .map(|bound| rename_type_param(bound, param, &this)),
                );
            }
            predicate => kept.extend(undispatched_part(&predicate, &target)),
        }
    }

    if !kept.is_empty() {
        erased.make_where_clause().predicates = kept;
    }

    ErasedGenerics {
        generics: erased,
        supertraits,
    }
}

/// `generics` without a `?Sized` on the type parameter `param`.
pub fn without_relaxed_bounds(generics: &Generics, param: &Ident) -> Generics {
    let mut generics = bounds_to_where_clause(generics);

    let Some(where_clause) = &mut generics.where_clause else {
        return generics;
    };

    where_clause.predicates = core::mem::take(&mut where_clause.predicates)
        .into_iter()
        .filter_map(|predicate| match predicate {
            WherePredicate::Type(predicate) if is_type_param(&predicate.bounded_ty, param) => {
                let bounds: Punctuated<_, _> = predicate
                    .bounds
                    .into_iter()
                    .filter(|bound| !is_relaxed(bound))
                    .collect();

                (!bounds.is_empty()).then(|| {
                    WherePredicate::Type(PredicateType {
                        bounds,
                        lifetimes: predicate.lifetimes,
                        bounded_ty: predicate.bounded_ty,
                        colon_token: predicate.colon_token,
                    })
                })
            }
            predicate => Some(predicate),
        })
        .collect();

    generics
}

/// Whether `ty` is the type parameter `param` alone.
fn is_type_param(ty: &Type, param: &Ident) -> bool {
    matches!(ungrouped(ty), Type::Path(ty) if ty.qself.is_none() && ty.path.is_ident(param))
}
