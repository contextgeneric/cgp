use quote::format_ident;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    GenericArgument, GenericParam, Generics, Ident, PathArguments, Type, TypeParamBound,
    WherePredicate,
};

use super::projections::*;
use crate::functions::parse_internal;
use crate::types::dispatch::{
    DispatchCallee, DispatchSpec, DispatchTarget, dispatched_bounds, where_predicate_mentions,
};

/// What every generated item shares, for the trait that the specification reads, a component's
/// provider trait or a plain trait: its parameters without the dispatched `P`, its bounds split by
/// whether they mention `P`, one type parameter per associated type, and, under a component's
/// receiver dispatch, one per imported type.
pub(super) struct TraitShape {
    pub(super) trait_ident: Ident,
    pub(super) vis: syn::Visibility,
    /// The trait's generics, with inline bounds moved to the `where` clause.
    pub(super) generics: Generics,
    /// `P`, the dispatched type parameter, or a plain trait's `__Variants__`, which its generics
    /// do not name.
    pub(super) param: Ident,
    /// What a matched variant calls.
    pub(super) callee: DispatchCallee,
    /// The trait's parameters other than `P`, as declared, without bounds.
    pub(super) other_params: Vec<GenericParam>,
    /// The same parameters as arguments.
    pub(super) other_args: Vec<GenericArgument>,
    /// The `where` predicates that do not mention `P`.
    pub(super) other_predicates: Vec<WherePredicate>,
    /// The trait's own associated types with the parameter that each walk takes for it.
    pub(super) assoc_types: Vec<(Ident, Ident)>,
    /// The bounds of each associated type, with `Self::X` replaced by `X`'s parameter.
    pub(super) assoc_bounds: Vec<Punctuated<TypeParamBound, syn::token::Plus>>,
    /// Under receiver dispatch, the imported types that the methods project on the context.
    pub(super) projections: Vec<Projection>,
}

impl TraitShape {
    pub(super) fn new(spec: &DispatchSpec) -> syn::Result<Self> {
        let generics = bounds_to_where_clause(spec.generics());
        let param = spec.param();
        let target = DispatchTarget::TypeParam(param.clone());

        let mut other_params = Vec::new();
        let mut other_args = Vec::new();

        for generic_param in &generics.params {
            match generic_param {
                GenericParam::Type(type_param) if &type_param.ident == param => {}
                GenericParam::Type(type_param) => {
                    let ident = &type_param.ident;
                    other_params.push(parse_internal!(#ident));
                    other_args.push(parse_internal!(#ident));
                }
                GenericParam::Lifetime(lifetime_param) => {
                    let lifetime = &lifetime_param.lifetime;
                    other_params.push(parse_internal!(#lifetime));
                    other_args.push(parse_internal!(#lifetime));
                }
                GenericParam::Const(const_param) => {
                    let ident = &const_param.ident;
                    let ty = &const_param.ty;
                    other_params.push(parse_internal!(const #ident: #ty));
                    other_args.push(parse_internal!(#ident));
                }
            }
        }

        let other_predicates = generics
            .where_clause
            .iter()
            .flat_map(|where_clause| where_clause.predicates.iter())
            .filter(|predicate| !where_predicate_mentions(predicate, &target))
            .cloned()
            .collect();

        let mut assoc_types: Vec<(Ident, Ident)> = Vec::new();

        for assoc_type in spec.associated_types() {
            let taken: Vec<&Ident> = assoc_types.iter().map(|(_, param)| param).collect();
            let assoc_param = assoc_type_param(&assoc_type.ident, param, &taken);
            assoc_types.push((assoc_type.ident.clone(), assoc_param));
        }

        let assoc_bounds = spec
            .associated_types()
            .iter()
            .map(|assoc_type| {
                let mut bounds = assoc_type.bounds.clone();
                let mut replacer = ReplaceSelfAssocTypes {
                    trait_ident: spec.prefix(),
                    assoc_types: &assoc_types,
                };

                for bound in &mut bounds {
                    replacer.visit_type_param_bound_mut(bound);
                }

                bounds
            })
            .collect();

        Ok(Self {
            trait_ident: spec.prefix().clone(),
            vis: spec.vis().clone(),
            generics,
            param: param.clone(),
            callee: spec.callee().clone(),
            other_params,
            other_args,
            other_predicates,
            assoc_types,
            assoc_bounds,
            projections: spec.projections().to_vec(),
        })
    }

    /// The trait's arguments with `P` replaced by `replacement`.
    pub(super) fn provider_args(&self, replacement: &Type) -> Vec<GenericArgument> {
        self.generics
            .params
            .iter()
            .map(|generic_param| -> GenericArgument {
                match generic_param {
                    GenericParam::Type(type_param) if type_param.ident == self.param => {
                        GenericArgument::Type(replacement.clone())
                    }
                    GenericParam::Type(type_param) => {
                        let ident = &type_param.ident;
                        GenericArgument::Type(syn::parse_quote!(#ident))
                    }
                    GenericParam::Lifetime(lifetime_param) => {
                        GenericArgument::Lifetime(lifetime_param.lifetime.clone())
                    }
                    GenericParam::Const(const_param) => {
                        let ident = &const_param.ident;
                        GenericArgument::Const(syn::parse_quote!(#ident))
                    }
                }
            })
            .collect()
    }

    /// The associated-type parameters, such as `__Summary__`.
    pub(super) fn assoc_params(&self) -> Vec<&Ident> {
        self.assoc_types.iter().map(|(_, param)| param).collect()
    }

    /// `__Value__: Tr<X = __X__>` for each imported type, so every payload shares it.
    pub(super) fn projection_predicates(&self) -> Vec<WherePredicate> {
        self.projections
            .iter()
            .map(|projection| {
                let mut trait_path = projection.trait_path.clone();
                let assoc_ident = &projection.assoc_ident;
                let param = &projection.param;
                let binding: GenericArgument = syn::parse_quote!(#assoc_ident = #param);

                if let Some(segment) = trait_path.segments.last_mut() {
                    match &mut segment.arguments {
                        PathArguments::AngleBracketed(arguments) => arguments.args.push(binding),
                        arguments => {
                            *arguments =
                                PathArguments::AngleBracketed(syn::parse_quote!(<#binding>))
                        }
                    }
                }

                syn::parse_quote!(__Value__: #trait_path)
            })
            .collect()
    }

    /// The bounds that mention `P`, rewritten for `__Value__`.
    pub(super) fn value_predicates(&self) -> Vec<WherePredicate> {
        dispatched_bounds(&self.generics, &self.param, &syn::parse_quote!(__Value__))
    }
}

/// The names that the walk's items declare as their own parameters.
const WALK_PARAMS: [&str; 5] = [
    "__Extractor__",
    "__Tag__",
    "__Value__",
    "__Rest__",
    "__Inner__",
];

/// The parameter that stands for the associated type `assoc_ident`: `__X__` for `X`, or `__Xn__`
/// with the least `n` that keeps it apart from the walk's own parameters, the dispatched `param`,
/// and the parameters in `taken`.
///
/// Postcondition: the result is none of `WALK_PARAMS`, not `param`, and not in `taken`.
pub(super) fn assoc_type_param(assoc_ident: &Ident, param: &Ident, taken: &[&Ident]) -> Ident {
    let is_free = |candidate: &Ident| {
        !WALK_PARAMS.iter().any(|walk_param| candidate == walk_param)
            && candidate != param
            && !taken.contains(&candidate)
    };

    let mut candidate = format_ident!("__{}__", assoc_ident);
    let mut index: usize = 1;

    while !is_free(&candidate) {
        candidate = format_ident!("__{}{}__", assoc_ident, index);
        index += 1;
    }

    candidate
}

/// The generics with each type parameter's inline bounds moved to the `where` clause, so every
/// bound that mentions the dispatched type is a `where` predicate.
pub(super) fn bounds_to_where_clause(generics: &Generics) -> Generics {
    let mut generics = generics.clone();
    let mut moved: Vec<WherePredicate> = Vec::new();

    for generic_param in &mut generics.params {
        if let GenericParam::Type(type_param) = generic_param
            && !type_param.bounds.is_empty()
        {
            let ident = &type_param.ident;
            let bounds = &type_param.bounds;
            moved.push(syn::parse_quote!(#ident: #bounds));
            type_param.bounds = Punctuated::new();
            type_param.colon_token = None;
        }
    }

    if !moved.is_empty() {
        let where_clause = generics.make_where_clause();
        let existing = core::mem::take(&mut where_clause.predicates);
        where_clause.predicates.extend(moved);
        where_clause.predicates.extend(existing);
    }

    generics
}

/// The associated type that `type_path` projects on `Self`, written `Self::X` or
/// `<Self as Tr>::X` with `Tr` named `trait_ident`, or `None` for any other path.
fn own_assoc_type_projected_on_self<'a>(
    type_path: &'a syn::TypePath,
    trait_ident: &Ident,
) -> Option<&'a Ident> {
    let segments = &type_path.path.segments;

    match &type_path.qself {
        None if segments.len() == 2 && segments[0].ident == "Self" => Some(&segments[1].ident),
        Some(qself)
            if matches!(&*qself.ty, Type::Path(inner)
                if inner.qself.is_none() && inner.path.is_ident("Self"))
                && qself.position >= 1
                && qself.position + 1 == segments.len()
                && &segments[qself.position - 1].ident == trait_ident =>
        {
            segments.last().map(|segment| &segment.ident)
        }
        _ => None,
    }
}

/// Replaces `Self::X` and `<Self as Trait>::X` for each of the trait's own associated types `X`
/// with its parameter, where `Trait` is named `trait_ident`; a projection through another trait
/// names that trait's type, which stays.
pub(super) struct ReplaceSelfAssocTypes<'a> {
    pub(super) trait_ident: &'a Ident,
    pub(super) assoc_types: &'a [(Ident, Ident)],
}

impl VisitMut for ReplaceSelfAssocTypes<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(type_path) = ty
            && let Some(ident) = own_assoc_type_projected_on_self(type_path, self.trait_ident)
            && let Some((_, param)) = self.assoc_types.iter().find(|(own, _)| own == ident)
        {
            *ty = syn::parse_quote!(#param);
            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}
