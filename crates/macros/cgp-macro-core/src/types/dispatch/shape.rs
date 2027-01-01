use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    GenericArgument, GenericParam, Generics, Ident, PathArguments, Type, TypeParamBound,
    WherePredicate,
};

use super::projections::*;
use crate::functions::parse_internal;
use crate::types::dispatch::{
    DispatchCallee, DispatchSpec, DispatchTarget, dispatched_bounds, is_relaxed, self_projection,
    undispatched_part,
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
    /// The `where` predicates that do not mention `P`, and the `?Sized` of another parameter
    /// whose other bounds do.
    pub(super) other_predicates: Vec<WherePredicate>,
    /// The trait's own associated types with the parameter that each walk takes for it.
    pub(super) assoc_types: Vec<(Ident, Ident)>,
    /// The bounds of each associated type, with `Self::X` replaced by `X`'s parameter.
    pub(super) assoc_bounds: Vec<Punctuated<TypeParamBound, syn::token::Plus>>,
    /// Under receiver dispatch, the imported types that the methods project on the context.
    pub(super) projections: Vec<Projection>,
    /// The parameters that a walk declares for the associated and the imported types, each with
    /// `?Sized` where the type may lack a known size.
    pub(super) type_params: Vec<GenericParam>,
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
            .filter_map(|predicate| undispatched_part(predicate, &target))
            .collect();

        let assoc_types: Vec<(Ident, Ident)> = spec
            .associated_types()
            .iter()
            .map(|assoc_type| (assoc_type.ident.clone(), assoc_type.param.clone()))
            .collect();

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

        let own_params = spec.associated_types().iter().map(|assoc_type| {
            let may_be_unsized = assoc_type.bounds.iter().any(is_relaxed);
            type_param(&assoc_type.param, may_be_unsized)
        });

        // An import's bounds are out of sight, so its uses decide.
        let imported_params = spec.projections().iter().map(|projection| {
            let may_be_unsized = spec
                .methods()
                .iter()
                .all(|method| stands_behind_references(&projection.ty, method.signature()));
            type_param(&projection.param, may_be_unsized)
        });

        let type_params = own_params.chain(imported_params).collect();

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
            type_params,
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

/// The declaration of the type parameter `ident`.
fn type_param(ident: &Ident, may_be_unsized: bool) -> GenericParam {
    if may_be_unsized {
        syn::parse_quote!(#ident: ?Sized)
    } else {
        syn::parse_quote!(#ident)
    }
}

/// The generics with each parameter's inline bounds moved to the `where` clause, so every bound is
/// a `where` predicate.
///
/// Postcondition: no parameter has a bound, and the `where` clause has the bounds of each
/// parameter, in order, before the author's predicates.
pub(super) fn bounds_to_where_clause(generics: &Generics) -> Generics {
    let mut generics = generics.clone();
    let mut moved: Vec<WherePredicate> = Vec::new();

    for generic_param in &mut generics.params {
        match generic_param {
            GenericParam::Type(param) if !param.bounds.is_empty() => {
                let (ident, bounds) = (&param.ident, &param.bounds);
                moved.push(syn::parse_quote!(#ident: #bounds));
                param.bounds = Punctuated::new();
                param.colon_token = None;
            }
            GenericParam::Lifetime(param) if !param.bounds.is_empty() => {
                let (lifetime, bounds) = (&param.lifetime, &param.bounds);
                moved.push(syn::parse_quote!(#lifetime: #bounds));
                param.bounds = Punctuated::new();
                param.colon_token = None;
            }
            _ => {}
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
            && let Some(projection) = self_projection(type_path)
            && projection
                .trait_ident
                .is_none_or(|trait_ident| trait_ident == self.trait_ident)
            && let Some((_, param)) = self
                .assoc_types
                .iter()
                .find(|(own, _)| own == projection.assoc_ident)
        {
            *ty = syn::parse_quote!(#param);
            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}
