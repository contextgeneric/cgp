use quote::format_ident;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Error, GenericArgument, GenericParam, Generics, Ident, ImplItem, ItemImpl, ItemTrait,
    PathArguments, TraitItem, Type, TypeParamBound, WherePredicate,
};

use super::projections::*;
use super::walk::*;
use crate::exports::{HasFields, UseDispatch};
use crate::functions::parse_internal;
use crate::types::dispatch::{DispatchTarget, dispatched_bounds, where_predicate_mentions};

/// What every generated item shares: the provider trait's parameters without `P`, its bounds
/// split by whether they mention `P`, one type parameter per associated type, and, under
/// receiver dispatch, one per imported type.
pub(super) struct TraitShape {
    pub(super) provider_ident: Ident,
    pub(super) vis: syn::Visibility,
    /// The provider trait's generics, with inline bounds moved to the `where` clause.
    pub(super) generics: Generics,
    /// `P`, the dispatched type parameter.
    pub(super) param: Ident,
    /// The provider trait's parameters other than `P`, as declared, without bounds.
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
    pub(super) fn new(
        provider_trait: &ItemTrait,
        param: &Ident,
        assoc_idents: &[Ident],
        projections: Vec<Projection>,
    ) -> syn::Result<Self> {
        let generics = bounds_to_where_clause(&provider_trait.generics);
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

        let assoc_types: Vec<(Ident, Ident)> = assoc_idents
            .iter()
            .map(|ident| (ident.clone(), format_ident!("__{}__", ident)))
            .collect();

        let mut assoc_bounds = Vec::new();

        for (ident, _) in &assoc_types {
            let assoc_type = provider_trait
                .items
                .iter()
                .find_map(|item| match item {
                    TraitItem::Type(assoc_type) if &assoc_type.ident == ident => Some(assoc_type),
                    _ => None,
                })
                .ok_or_else(|| Error::new_spanned(ident, "no such associated type"))?;

            let mut bounds = assoc_type.bounds.clone();
            let mut replacer = ReplaceSelfAssocTypes {
                assoc_types: &assoc_types,
            };

            for bound in &mut bounds {
                replacer.visit_type_param_bound_mut(bound);
            }

            assoc_bounds.push(bounds);
        }

        Ok(Self {
            provider_ident: provider_trait.ident.clone(),
            vis: provider_trait.vis.clone(),
            generics,
            param: param.clone(),
            other_params,
            other_args,
            other_predicates,
            assoc_types,
            assoc_bounds,
            projections,
        })
    }

    /// The provider trait's arguments with `P` replaced by `replacement`.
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

    /// `__Inner__: Provider<…, __Value__, …>`, with `__Value__` in `P`'s position, and with
    /// `Summary = __Summary__` for each associated type when `with_assoc_equalities` is set.
    pub(super) fn inner_bound(&self, with_assoc_equalities: bool) -> syn::Result<WherePredicate> {
        let provider_ident = &self.provider_ident;
        let value: Type = parse_internal!(__Value__);
        let mut args = self.provider_args(&value);

        if with_assoc_equalities {
            for (ident, param) in &self.assoc_types {
                args.push(parse_internal!(#ident = #param));
            }
        }

        Ok(parse_internal!(__Inner__: #provider_ident < #(#args),* >))
    }

    /// The bounds that mention `P`, rewritten for `__Value__`.
    pub(super) fn value_predicates(&self) -> Vec<WherePredicate> {
        dispatched_bounds(&self.generics, &self.param, &syn::parse_quote!(__Value__))
    }

    /// The `UseDispatch<__Inner__>` impl of the provider trait.
    pub(super) fn to_use_dispatch_impl(
        &self,
        walks: &[MethodWalk],
        provider_trait: &ItemTrait,
    ) -> syn::Result<ItemImpl> {
        let param = &self.param;
        let provider_ident = &self.provider_ident;
        let provider_args = self.provider_args(&parse_internal!(#param));
        let other_args = &self.other_args;
        let assoc_params = self.assoc_params();

        let mut generics = self.generics.clone();
        generics.params.push(parse_internal!(__Inner__));

        for param_ident in &assoc_params {
            generics.params.push(parse_internal!(#param_ident));
        }

        let mut predicates: Vec<WherePredicate> = Vec::new();

        let mut extractor_traits: Vec<Type> = Vec::new();
        for walk in walks {
            let extractor_trait = walk.form.extractor_trait();
            if !extractor_traits.iter().any(|ty| ty == &extractor_trait) {
                extractor_traits.push(extractor_trait);
            }
        }

        predicates.push(parse_internal!(#param: #HasFields #(+ #extractor_traits)*));

        for ((ident, assoc_param), bounds) in self.assoc_types.iter().zip(&self.assoc_bounds) {
            let helper_ident = format_ident!("__{}__type__{}", self.provider_ident, ident);
            predicates.push(parse_internal! {
                <#param as #HasFields>::Fields:
                    #helper_ident < #(#other_args,)* __Inner__, #ident = #assoc_param >
            });

            if !bounds.is_empty() {
                predicates.push(parse_internal!(#assoc_param: #bounds));
            }
        }

        for walk in walks {
            predicates.extend(walk.to_use_dispatch_predicates(self)?);
        }

        generics.make_where_clause().predicates.extend(predicates);

        let mut items: Vec<ImplItem> = Vec::new();

        for (ident, assoc_param) in &self.assoc_types {
            items.push(parse_internal!(type #ident = #assoc_param;));
        }

        for walk in walks {
            items.push(ImplItem::Fn(walk.to_use_dispatch_method(self)?));
        }

        Ok(ItemImpl {
            attrs: provider_trait.attrs.clone(),
            defaultness: None,
            unsafety: provider_trait.unsafety,
            impl_token: Default::default(),
            generics,
            trait_: Some((
                None,
                parse_internal!(#provider_ident < #(#provider_args),* >),
                Default::default(),
            )),
            self_ty: Box::new(parse_internal!(#UseDispatch<__Inner__>)),
            brace_token: Default::default(),
            items,
        })
    }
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

/// Replaces `Self::X` for each of the trait's own associated types `X` with its parameter.
pub(super) struct ReplaceSelfAssocTypes<'a> {
    pub(super) assoc_types: &'a [(Ident, Ident)],
}

impl VisitMut for ReplaceSelfAssocTypes<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Path(type_path) = ty
            && type_path.qself.is_none()
            && type_path.path.segments.len() == 2
            && type_path.path.segments[0].ident == "Self"
            && let Some((_, param)) = self
                .assoc_types
                .iter()
                .find(|(ident, _)| *ident == type_path.path.segments[1].ident)
        {
            *ty = syn::parse_quote!(#param);
            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}
