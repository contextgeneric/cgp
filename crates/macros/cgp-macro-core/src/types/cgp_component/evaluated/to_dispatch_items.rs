use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit::Visit;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Error, Expr, FnArg, GenericArgument, GenericParam, Generics, Ident, ImplItem, Item, ItemImpl,
    ItemTrait, Pat, PathArguments, ReturnType, Signature, TraitItem, TraitItemFn, Type,
    TypeParamBound, WherePredicate,
};

use crate::exports::{
    Either, ExtractField, Field, FinalizeExtract, HasExtractor, HasExtractorMut, HasExtractorRef,
    HasFields, UseDispatch, Void,
};
use crate::functions::parse_internal;
use crate::types::attributes::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchRecords, DispatchTarget,
    dispatched_bounds, where_predicate_mentions,
};
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// The hidden traits and impls that `#[derive_dispatch]` adds, one helper trait per
    /// associated type and one walk trait per method, or nothing for a component without the
    /// attribute. A walk trait is implemented on the enum's variant list, `Either` for a variant
    /// and `Void` for the end, and tries each variant in turn. The `UseDispatch` impl is a
    /// provider impl, so [`Self::to_use_dispatch_provider_impl`] emits it with the other provider
    /// impls. A component dispatches on an argument's type parameter or, when every method marks
    /// its receiver, on its context.
    pub fn to_dispatch_items(&self) -> syn::Result<Vec<Item>> {
        match self.dispatch_parts()? {
            Some(parts) => Ok(parts.items),
            None => Ok(Vec::new()),
        }
    }

    /// The `UseDispatch` provider impl of a `#[derive_dispatch]` component, or `None` without the
    /// attribute.
    pub fn to_use_dispatch_provider_impl(&self) -> syn::Result<Option<ItemProviderImpl>> {
        Ok(self.dispatch_parts()?.map(|parts| ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl: parts.use_dispatch_impl,
        }))
    }

    fn dispatch_parts(&self) -> syn::Result<Option<DispatchItems>> {
        let Some(derive_dispatch) = &self.attributes.derive_dispatch else {
            return Ok(None);
        };

        let records = &derive_dispatch.records;

        match &records.target {
            DispatchTarget::TypeParam(_) => {
                to_argument_dispatch_items(&self.provider_trait, &self.consumer_trait, records)
                    .map(Some)
            }
            DispatchTarget::Receiver => to_receiver_dispatch_items(
                &self.provider_trait,
                &self.consumer_trait,
                records,
                &self.args.context_ident,
            )
            .map(Some),
        }
    }
}

/// The items generated for one `#[derive_dispatch]` component.
pub struct DispatchItems {
    /// The hidden helper and walk traits with their impls, in order: one helper per associated
    /// type, then one walk per method.
    pub items: Vec<Item>,
    /// The impl of the provider trait for `UseDispatch<__Inner__>`.
    pub use_dispatch_impl: ItemImpl,
}

/// Generates the walk for a component that dispatches on an argument of type parameter `P`.
///
/// Precondition: `records` came from `extract_dispatch` on the trait that `consumer_trait` and
/// `provider_trait` derive from, with a `TypeParam(P)` target; `provider_trait` takes each
/// method's arguments in the consumer trait's order, its receiver first as the context argument.
///
/// Postcondition: one helper trait with its `Either` impl per associated type, then one walk
/// trait with its `Either` and `Void` impls per method, in the trait's order, and the
/// `UseDispatch` impl, whose method `m` calls `m`'s walk with the marked argument's extractor in
/// its place and every other argument by position. The `Either` impl of a walk calls `__Inner__`
/// on a matched payload with the other arguments unchanged, and passes the remainder and the
/// same arguments to the rest of the walk on a miss. A walk method carries the provider method's
/// `#[track_caller]` and no other attribute of it.
pub fn to_argument_dispatch_items(
    provider_trait: &ItemTrait,
    consumer_trait: &ItemTrait,
    records: &DispatchRecords,
) -> syn::Result<DispatchItems> {
    let DispatchTarget::TypeParam(param) = &records.target else {
        return Err(Error::new_spanned(
            &provider_trait.ident,
            "argument dispatch needs a type parameter target",
        ));
    };

    build_dispatch_items(provider_trait, consumer_trait, records, param, Vec::new())
}

/// Generates the walk for a component whose methods mark their receiver, so it dispatches on
/// the enum that is its context.
///
/// Precondition: `records` came from `extract_dispatch` on the trait that `consumer_trait` and
/// `provider_trait` derive from, with the `Receiver` target; `context_ident` names the provider
/// trait's context parameter, whose argument comes first in each method.
///
/// Postcondition: the items of [`to_argument_dispatch_items`] with the context in the role of
/// `P`: each walk drops the context argument, its `Either` impl calls `__Inner__` with the
/// payload as the context, and the `UseDispatch` impl reads the extractor from the context.
/// Each type in `records.imported_types` that a method's signature projects on the context, as
/// `<__Context__ as Tr>::X`, becomes a walk parameter such as `__X__`. The `Either` impl requires
/// the payload to share it through `__Value__: Tr<X = __X__>`, and the `UseDispatch` impl sets
/// it to the context's projection.
pub fn to_receiver_dispatch_items(
    provider_trait: &ItemTrait,
    consumer_trait: &ItemTrait,
    records: &DispatchRecords,
    context_ident: &Ident,
) -> syn::Result<DispatchItems> {
    if records.target != DispatchTarget::Receiver {
        return Err(Error::new_spanned(
            &provider_trait.ident,
            "receiver dispatch needs the receiver target",
        ));
    }

    let projections = imported_projections(provider_trait, context_ident, &records.imported_types);

    build_dispatch_items(
        provider_trait,
        consumer_trait,
        records,
        context_ident,
        projections,
    )
}

/// The items for a component that dispatches on `param`, the trait's type parameter or its
/// context, with `projections` as the walk's extra parameters.
fn build_dispatch_items(
    provider_trait: &ItemTrait,
    consumer_trait: &ItemTrait,
    records: &DispatchRecords,
    param: &Ident,
    projections: Vec<Projection>,
) -> syn::Result<DispatchItems> {
    let shape = TraitShape::new(
        provider_trait,
        param,
        &records.associated_types,
        projections,
    )?;

    let mut items = Vec::new();

    for assoc_ident in &records.associated_types {
        items.extend(shape.to_assoc_helper(assoc_ident)?);
    }

    let mut walks = Vec::new();

    for record in &records.methods {
        let provider_method = find_method(provider_trait, &record.ident)?;
        let has_receiver = find_method(consumer_trait, &record.ident)?
            .sig
            .receiver()
            .is_some();

        let walk = MethodWalk::new(&shape, record, provider_method, has_receiver)?;
        items.extend(walk.to_items(&shape)?);
        walks.push(walk);
    }

    let use_dispatch_impl = shape.to_use_dispatch_impl(&walks, provider_trait)?;

    Ok(DispatchItems {
        items,
        use_dispatch_impl,
    })
}

fn find_method<'a>(item_trait: &'a ItemTrait, ident: &Ident) -> syn::Result<&'a TraitItemFn> {
    item_trait
        .items
        .iter()
        .find_map(|item| match item {
            TraitItem::Fn(method) if &method.sig.ident == ident => Some(method),
            _ => None,
        })
        .ok_or_else(|| Error::new_spanned(ident, "the dispatch record names no such method"))
}

/// An imported type that a receiver-dispatched trait projects on its context, such as
/// `<__Context__ as HasErrorType>::Error`, which every payload must share with the enum.
struct Projection {
    /// The projection as the provider trait writes it.
    ty: Type,
    /// The trait it projects through, such as `HasErrorType`.
    trait_path: syn::Path,
    /// The associated type, such as `Error`.
    assoc_ident: Ident,
    /// The walk parameter that stands for it, such as `__Error__`.
    param: Ident,
}

/// The projections on `context_ident` of the types in `imported_types` that the provider
/// trait's methods name, each once, in the order of first use.
///
/// Postcondition: each projection's parameter is `__X__` for its associated type `X`, or
/// `__Xn__` with the least `n` that keeps the parameters distinct.
fn imported_projections(
    provider_trait: &ItemTrait,
    context_ident: &Ident,
    imported_types: &[Ident],
) -> Vec<Projection> {
    let mut collector = ProjectionCollector {
        context_ident,
        imported_types,
        projections: Vec::new(),
    };

    for item in &provider_trait.items {
        if let TraitItem::Fn(method) = item {
            syn::visit::Visit::visit_signature(&mut collector, &method.sig);
        }
    }

    collector.projections
}

struct ProjectionCollector<'a> {
    context_ident: &'a Ident,
    imported_types: &'a [Ident],
    projections: Vec<Projection>,
}

impl<'ast> syn::visit::Visit<'ast> for ProjectionCollector<'_> {
    fn visit_type_path(&mut self, type_path: &'ast syn::TypePath) {
        if let Some(qself) = &type_path.qself
            && matches!(&*qself.ty, Type::Path(inner)
                if inner.qself.is_none() && inner.path.is_ident(self.context_ident))
            && qself.position + 1 == type_path.path.segments.len()
            && let Some(assoc) = type_path.path.segments.last()
            && self.imported_types.contains(&assoc.ident)
        {
            let ty = Type::Path(type_path.clone());

            if !self
                .projections
                .iter()
                .any(|projection| projection.ty == ty)
            {
                let trait_path = syn::Path {
                    leading_colon: type_path.path.leading_colon,
                    segments: type_path
                        .path
                        .segments
                        .iter()
                        .take(qself.position)
                        .cloned()
                        .collect(),
                };

                // Two imports may share an associated type's name, as `Error` from two traits,
                // so a later one takes a numbered parameter.
                let taken = |param: &Ident| self.projections.iter().any(|p| &p.param == param);
                let mut param = format_ident!("__{}__", assoc.ident);
                let mut index: usize = 1;
                while taken(&param) {
                    param = format_ident!("__{}{}__", assoc.ident, index);
                    index += 1;
                }

                self.projections.push(Projection {
                    ty,
                    trait_path,
                    assoc_ident: assoc.ident.clone(),
                    param,
                });
            }

            return;
        }

        syn::visit::visit_type_path(self, type_path);
    }
}

/// Replaces each projection with its walk parameter.
struct ReplaceProjections<'a> {
    projections: &'a [Projection],
}

impl VisitMut for ReplaceProjections<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Some(projection) = self
            .projections
            .iter()
            .find(|projection| &projection.ty == ty)
        {
            let param = &projection.param;
            *ty = syn::parse_quote!(#param);
            return;
        }

        visit_mut::visit_type_mut(self, ty);
    }
}

/// What every generated item shares: the provider trait's parameters without `P`, its bounds
/// split by whether they mention `P`, one type parameter per associated type, and, under
/// receiver dispatch, one per imported type.
struct TraitShape {
    provider_ident: Ident,
    vis: syn::Visibility,
    /// The provider trait's generics, with inline bounds moved to the `where` clause.
    generics: Generics,
    /// `P`, the dispatched type parameter.
    param: Ident,
    /// The provider trait's parameters other than `P`, as declared, without bounds.
    other_params: Vec<GenericParam>,
    /// The same parameters as arguments.
    other_args: Vec<GenericArgument>,
    /// The `where` predicates that do not mention `P`.
    other_predicates: Vec<WherePredicate>,
    /// The trait's own associated types with the parameter that each walk takes for it.
    assoc_types: Vec<(Ident, Ident)>,
    /// The bounds of each associated type, with `Self::X` replaced by `X`'s parameter.
    assoc_bounds: Vec<Punctuated<TypeParamBound, syn::token::Plus>>,
    /// Under receiver dispatch, the imported types that the methods project on the context.
    projections: Vec<Projection>,
}

impl TraitShape {
    fn new(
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
    fn provider_args(&self, replacement: &Type) -> Vec<GenericArgument> {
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
    fn assoc_params(&self) -> Vec<&Ident> {
        self.assoc_types.iter().map(|(_, param)| param).collect()
    }

    /// `__Value__: Tr<X = __X__>` for each imported type, so every payload shares it.
    fn projection_predicates(&self) -> Vec<WherePredicate> {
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
    fn inner_bound(&self, with_assoc_equalities: bool) -> syn::Result<WherePredicate> {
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
    fn value_predicates(&self) -> Vec<WherePredicate> {
        dispatched_bounds(&self.generics, &self.param, &syn::parse_quote!(__Value__))
    }

    /// The helper trait for the associated type `assoc_ident` and its `Either` impl, which reads
    /// the type from the first variant's provider.
    fn to_assoc_helper(&self, assoc_ident: &Ident) -> syn::Result<Vec<Item>> {
        let helper_ident = format_ident!("__{}__type__{}", self.provider_ident, assoc_ident);
        let vis = &self.vis;
        let other_params = &self.other_params;
        let other_args = &self.other_args;
        let other_predicates = &self.other_predicates;
        let value_predicates = self.value_predicates();
        let inner_bound = self.inner_bound(false)?;
        let provider_ident = &self.provider_ident;
        let provider_args = self.provider_args(&parse_internal!(__Value__));

        let helper_trait: ItemTrait = parse_internal! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis trait #helper_ident < #(#other_params,)* __Inner__ >
            where
                #(#other_predicates,)*
            {
                type #assoc_ident;
            }
        };

        let helper_impl: ItemImpl = parse_internal! {
            impl < #(#other_params,)* __Inner__, __Tag__, __Value__, __Rest__ >
                #helper_ident < #(#other_args,)* __Inner__ >
                for #Either < #Field < __Tag__, __Value__ >, __Rest__ >
            where
                #(#other_predicates,)*
                #(#value_predicates,)*
                #inner_bound,
            {
                type #assoc_ident =
                    < __Inner__ as #provider_ident < #(#provider_args),* > > :: #assoc_ident;
            }
        };

        Ok(vec![Item::Trait(helper_trait), Item::Impl(helper_impl)])
    }

    /// The `UseDispatch<__Inner__>` impl of the provider trait.
    fn to_use_dispatch_impl(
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

impl DispatchForm {
    fn extractor_trait(&self) -> Type {
        match self {
            DispatchForm::Owned => syn::parse_quote!(#HasExtractor),
            DispatchForm::Ref(_) => syn::parse_quote!(#HasExtractorRef),
            DispatchForm::Mut(_) => syn::parse_quote!(#HasExtractorMut),
        }
    }

    fn is_borrowed(&self) -> bool {
        !matches!(self, DispatchForm::Owned)
    }
}

/// One method's walk: its trait name, its signature with the marked argument's place taken by
/// the extractor, and how it returns.
struct MethodWalk {
    walk_ident: Ident,
    method_ident: Ident,
    form: DispatchForm,
    /// The index of the marked argument among the provider method's inputs.
    marked_index: usize,
    /// The provider method's signature, with each argument renamed by position and the trait's
    /// own associated types replaced by their parameters.
    signature: Signature,
    /// The provider method's own signature, with each argument renamed by position, for the
    /// `UseDispatch` impl.
    impl_signature: Signature,
    /// The method's output: `Some(ty)` for an `async fn` or a method that returns
    /// `impl Future<Output = ty>`, whose walk returns a future.
    future_output: Option<Type>,
    /// The lifetime of a marked borrow that names a lifetime the method does not declare, such
    /// as a trait's `'a` in `&'a self` or `'static`, which the walk takes as it is instead of
    /// quantifying `'__a__`.
    fixed_lifetime: Option<syn::Lifetime>,
    /// The provider method's `#[track_caller]`, if any, which the walk method takes so that a
    /// caller's location passes through the walk to the payload's provider.
    track_caller: Vec<syn::Attribute>,
    /// Whether a quantified walk drops its `'__a__` parameter, as for an asynchronous method whose
    /// walk signature names `'__a__` only in the marked argument. The walk's `Either` impl then
    /// reads the payload through `Borrow` or `BorrowMut`. rustc proves the dispatched future
    /// `Send` for a borrowed input only without the parameter (rust-lang/rust#100013).
    lifetime_free: bool,
}

impl MethodWalk {
    fn new(
        shape: &TraitShape,
        record: &DispatchMethodRecord,
        provider_method: &TraitItemFn,
        has_receiver: bool,
    ) -> syn::Result<Self> {
        // The receiver is the provider method's first argument, the context.
        let marked_index = match record.position {
            DispatchPosition::Argument(position) => position + usize::from(has_receiver),
            DispatchPosition::Receiver if has_receiver => 0,
            DispatchPosition::Receiver => {
                return Err(Error::new_spanned(
                    &record.ident,
                    "receiver dispatch needs a receiver",
                ));
            }
        };
        let mut impl_signature = provider_method.sig.clone();

        for (index, input) in impl_signature.inputs.iter_mut().enumerate() {
            if let FnArg::Typed(argument) = input {
                let ident = positional_ident(index);
                *argument.pat = Pat::Ident(syn::PatIdent {
                    attrs: Vec::new(),
                    by_ref: None,
                    mutability: None,
                    ident,
                    subpat: None,
                });
            }
        }

        let mut signature = impl_signature.clone();
        let mut replacer = ReplaceSelfAssocTypes {
            assoc_types: &shape.assoc_types,
        };
        replacer.visit_signature_mut(&mut signature);

        ReplaceProjections {
            projections: &shape.projections,
        }
        .visit_signature_mut(&mut signature);

        let fixed_lifetime = fixed_lifetime(&provider_method.sig, &record.form);
        let walk_lifetime = fixed_lifetime
            .clone()
            .unwrap_or_else(|| syn::parse_quote!('__a__));

        // A named lifetime that is not fixed is the method's own, which the walk replaces.
        let method_lifetime = match (&record.form, &fixed_lifetime) {
            (DispatchForm::Ref(Some(lifetime)) | DispatchForm::Mut(Some(lifetime)), None) => {
                Some(lifetime)
            }
            _ => None,
        };

        tie_walk_lifetime(
            &mut signature,
            method_lifetime,
            &record.form,
            &record.position,
            &walk_lifetime,
        );

        let future_output = future_output(&signature);
        let lifetime_free = future_output.is_some()
            && record.form.is_borrowed()
            && fixed_lifetime.is_none()
            && !names_lifetime_outside(&signature, marked_index, &walk_lifetime);

        let track_caller = provider_method
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("track_caller"))
            .cloned()
            .collect();

        Ok(Self {
            walk_ident: format_ident!("__{}__method__{}", shape.provider_ident, record.ident),
            method_ident: record.ident.clone(),
            form: record.form.clone(),
            marked_index,
            signature,
            impl_signature,
            future_output,
            fixed_lifetime,
            track_caller,
            lifetime_free,
        })
    }

    /// Whether the walk trait takes `'__a__` as a parameter.
    fn has_lifetime_param(&self) -> bool {
        self.is_quantified() && !self.lifetime_free
    }

    /// Whether the walk quantifies its own `'__a__`: a borrowed form without a fixed lifetime.
    fn is_quantified(&self) -> bool {
        self.form.is_borrowed() && self.fixed_lifetime.is_none()
    }

    /// The lifetime of the marked borrow in the walk: the fixed one, or `'__a__`.
    fn walk_lifetime(&self) -> syn::Lifetime {
        self.fixed_lifetime
            .clone()
            .unwrap_or_else(|| syn::parse_quote!('__a__))
    }

    /// The walk trait's own parameters: `'__a__` for a borrowed form, the provider trait's other
    /// parameters, `__Inner__`, `__Extractor__`, and the associated-type and imported-type
    /// parameters.
    fn trait_params(&self, shape: &TraitShape) -> Vec<GenericParam> {
        let mut params: Vec<GenericParam> = Vec::new();

        if self.has_lifetime_param() {
            params.push(syn::parse_quote!('__a__));
        }

        params.extend(shape.other_params.iter().cloned());
        params.push(syn::parse_quote!(__Inner__));
        params.push(syn::parse_quote!(__Extractor__));

        for param in shape.assoc_params() {
            params.push(syn::parse_quote!(#param));
        }

        for projection in &shape.projections {
            let param = &projection.param;
            params.push(syn::parse_quote!(#param));
        }

        params
    }

    /// The walk trait's arguments, with `extractor` in the `__Extractor__` position, and each
    /// imported type as its walk parameter, or as its projection on the context for the
    /// `UseDispatch` impl when `projected` is set.
    fn trait_args(
        &self,
        shape: &TraitShape,
        extractor: &Type,
        projected: bool,
    ) -> Vec<GenericArgument> {
        let mut args: Vec<GenericArgument> = Vec::new();

        if self.has_lifetime_param() {
            args.push(syn::parse_quote!('__a__));
        }

        args.extend(shape.other_args.iter().cloned());
        args.push(syn::parse_quote!(__Inner__));
        args.push(GenericArgument::Type(extractor.clone()));

        for param in shape.assoc_params() {
            args.push(syn::parse_quote!(#param));
        }

        for projection in &shape.projections {
            let arg = if projected {
                projection.ty.clone()
            } else {
                let param = &projection.param;
                syn::parse_quote!(#param)
            };
            args.push(GenericArgument::Type(arg));
        }

        args
    }

    /// The walk method's signature: `dispatch`, with the extractor in the marked argument's
    /// place, no `async`, and a future as its output when the method is asynchronous.
    fn walk_signature(&self) -> syn::Result<Signature> {
        let mut signature = self.signature.clone();
        signature.ident = Ident::new("dispatch", Span::call_site());
        signature.asyncness = None;

        let marked = positional_ident(self.marked_index);
        let marked_input = signature
            .inputs
            .iter_mut()
            .nth(self.marked_index)
            .ok_or_else(|| Error::new_spanned(&self.method_ident, "no marked argument"))?;
        *marked_input = parse_internal!(#marked: __Extractor__);

        if let Some(output) = &self.future_output {
            signature.output = parse_internal!(-> impl ::core::future::Future<Output = #output>);
        }

        Ok(signature)
    }

    /// The arguments that pass the walk's inputs on, with `marked` in the marked position.
    fn call_args(&self, marked: Expr) -> Punctuated<Expr, Comma> {
        self.signature
            .inputs
            .iter()
            .enumerate()
            .map(|(index, _)| {
                if index == self.marked_index {
                    marked.clone()
                } else {
                    let ident = positional_ident(index);
                    syn::parse_quote!(#ident)
                }
            })
            .collect()
    }

    fn await_suffix(&self) -> proc_macro2::TokenStream {
        if self.future_output.is_some() {
            quote!(.await)
        } else {
            quote!()
        }
    }

    /// The body that wraps `expr` in `async move` for an asynchronous method.
    fn wrap_body(&self, expr: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        if self.future_output.is_some() {
            quote!({ async move { #expr } })
        } else {
            quote!({ #expr })
        }
    }

    /// The walk trait with its `Either` and `Void` impls.
    fn to_items(&self, shape: &TraitShape) -> syn::Result<Vec<Item>> {
        let walk_ident = &self.walk_ident;
        let vis = &shape.vis;
        let trait_params = self.trait_params(shape);
        let other_predicates = &shape.other_predicates;
        let walk_signature = self.walk_signature()?;
        let track_caller = &self.track_caller;

        let walk_trait: ItemTrait = parse_internal! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis trait #walk_ident < #(#trait_params),* >
            where
                #(#other_predicates,)*
            {
                #(#track_caller)*
                #walk_signature;
            }
        };

        let marked = positional_ident(self.marked_index);
        let method_ident = &self.method_ident;
        let await_suffix = self.await_suffix();

        let remainder: Type = parse_internal!(<__Extractor__ as #ExtractField<__Tag__>>::Remainder);
        let rest_args_generic = self.trait_args(shape, &remainder, false);
        let inner_value: Expr = match (&self.form, self.lifetime_free) {
            (DispatchForm::Ref(_), true) => {
                parse_internal!(::core::borrow::Borrow::<__Value__>::borrow(&__value__))
            }
            (DispatchForm::Mut(_), true) => {
                parse_internal!(::core::borrow::BorrowMut::<__Value__>::borrow_mut(
                    &mut __value__
                ))
            }
            _ => parse_internal!(__value__),
        };
        let inner_args = self.call_args(inner_value);
        let rest_args = self.call_args(parse_internal!(__remainder__));
        let provider_ident = &shape.provider_ident;
        let inner_provider_args = shape.provider_args(&parse_internal!(__Value__));

        let value_binding = if matches!(self.form, DispatchForm::Mut(_)) && self.lifetime_free {
            quote!(mut __value__)
        } else {
            quote!(__value__)
        };

        let either_body = self.wrap_body(quote! {
            match #ExtractField::extract_field(#marked, ::core::marker::PhantomData::<__Tag__>) {
                ::core::result::Result::Ok(#value_binding) =>
                    <__Inner__ as #provider_ident < #(#inner_provider_args),* >>::#method_ident(
                        #inner_args
                    ) #await_suffix,
                ::core::result::Result::Err(__remainder__) =>
                    <__Rest__ as #walk_ident < #(#rest_args_generic),* >>::dispatch(#rest_args)
                        #await_suffix,
            }
        });

        let walk_lifetime = self.walk_lifetime();

        let value_type: Type = match &self.form {
            DispatchForm::Owned => parse_internal!(__Value__),
            DispatchForm::Ref(_) => parse_internal!(&#walk_lifetime __Value__),
            DispatchForm::Mut(_) => parse_internal!(&#walk_lifetime mut __Value__),
        };

        let lifetime_bound: Vec<WherePredicate> = if self.form.is_borrowed() && !self.lifetime_free
        {
            vec![parse_internal!(__Value__: #walk_lifetime)]
        } else {
            Vec::new()
        };

        let extracted: Type = parse_internal!(<__Extractor__ as #ExtractField<__Tag__>>::Value);
        let extractor_bound: Vec<WherePredicate> = match (&self.form, self.lifetime_free) {
            (DispatchForm::Ref(_), true) => vec![
                parse_internal!(__Extractor__: #ExtractField<__Tag__>),
                parse_internal!(#extracted: ::core::borrow::Borrow<__Value__>),
            ],
            (DispatchForm::Mut(_), true) => vec![
                parse_internal!(__Extractor__: #ExtractField<__Tag__>),
                parse_internal!(#extracted: ::core::borrow::BorrowMut<__Value__>),
            ],
            _ => vec![parse_internal!(
                __Extractor__: #ExtractField<__Tag__, Value = #value_type>
            )],
        };

        let value_predicates = shape.value_predicates();
        let inner_bound = shape.inner_bound(true)?;
        let self_args = self.trait_args(shape, &parse_internal!(__Extractor__), false);
        let projection_predicates = shape.projection_predicates();

        let mut either_impl_params = self.trait_params(shape);
        either_impl_params.push(parse_internal!(__Tag__));
        either_impl_params.push(parse_internal!(__Value__));
        either_impl_params.push(parse_internal!(__Rest__));

        let either_impl: ItemImpl = parse_internal! {
            impl < #(#either_impl_params),* > #walk_ident < #(#self_args),* >
                for #Either < #Field < __Tag__, __Value__ >, __Rest__ >
            where
                #(#other_predicates,)*
                #(#value_predicates,)*
                #(#lifetime_bound,)*
                #(#projection_predicates,)*
                #(#extractor_bound,)*
                #inner_bound,
                __Rest__: #walk_ident < #(#rest_args_generic),* >,
            {
                #walk_signature #either_body
            }
        };

        let void_signature = unused_inputs(&walk_signature, self.marked_index);
        let void_body = self.wrap_body(quote!(#FinalizeExtract::finalize_extract(#marked)));

        let void_impl: ItemImpl = parse_internal! {
            impl < #(#trait_params),* > #walk_ident < #(#self_args),* > for #Void
            where
                #(#other_predicates,)*
                __Extractor__: #FinalizeExtract,
            {
                #void_signature #void_body
            }
        };

        Ok(vec![
            Item::Trait(walk_trait),
            Item::Impl(either_impl),
            Item::Impl(void_impl),
        ])
    }

    /// The bounds on `P::Fields` that the `UseDispatch` impl needs for this walk: `for<'__a__>`
    /// over the extractor for a quantified walk, or, for a fixed lifetime `'l`, the bound at
    /// `'l` with `P: 'l`, which the extractor's type requires.
    fn to_use_dispatch_predicates(&self, shape: &TraitShape) -> syn::Result<Vec<WherePredicate>> {
        let param = &shape.param;
        let walk_ident = &self.walk_ident;
        let walk_lifetime = self.walk_lifetime();

        let extractor: Type = match &self.form {
            DispatchForm::Owned => parse_internal!(<#param as #HasExtractor>::Extractor),
            DispatchForm::Ref(_) => {
                parse_internal!(<#param as #HasExtractorRef>::ExtractorRef<#walk_lifetime>)
            }
            DispatchForm::Mut(_) => {
                parse_internal!(<#param as #HasExtractorMut>::ExtractorMut<#walk_lifetime>)
            }
        };

        let args = self.trait_args(shape, &extractor, true);

        if self.is_quantified() {
            Ok(vec![parse_internal! {
                for<'__a__> <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
            }])
        } else if self.form.is_borrowed() {
            Ok(vec![
                parse_internal!(#param: #walk_lifetime),
                parse_internal! {
                    <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
                },
            ])
        } else {
            Ok(vec![parse_internal! {
                <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
            }])
        }
    }

    /// The `UseDispatch` impl's method, which calls the walk with the marked argument's
    /// extractor.
    fn to_use_dispatch_method(&self, shape: &TraitShape) -> syn::Result<syn::ImplItemFn> {
        let param = &shape.param;
        let walk_ident = &self.walk_ident;
        let marked = positional_ident(self.marked_index);

        let extractor_expr: Expr = match &self.form {
            DispatchForm::Owned => parse_internal!(#HasExtractor::to_extractor(#marked)),
            DispatchForm::Ref(_) => parse_internal!(#HasExtractorRef::extractor_ref(#marked)),
            DispatchForm::Mut(_) => parse_internal!(#HasExtractorMut::extractor_mut(#marked)),
        };

        let infer: Type = parse_internal!(_);
        let mut args = self.trait_args(shape, &infer, true);

        if self.has_lifetime_param() {
            args[0] = parse_internal!('_);
        }

        let call_args = self.call_args(extractor_expr);
        let call = quote! {
            < <#param as #HasFields>::Fields as #walk_ident < #(#args),* > >::dispatch(#call_args)
        };

        let mut sig = self.impl_signature.clone();
        crate::functions::strip_parameter_mutability(&mut sig);

        let block: syn::Block = if sig.asyncness.is_some() {
            parse_internal!({ #call.await })
        } else {
            parse_internal!({ #call })
        };

        Ok(syn::ImplItemFn {
            attrs: Vec::new(),
            vis: syn::Visibility::Inherited,
            defaultness: None,
            sig,
            block,
        })
    }
}

/// The lifetime that a marked borrow names when the method does not declare it, such as a
/// trait's lifetime parameter or `'static`, or `None` for an owned form, an elided borrow, or a
/// method lifetime.
fn fixed_lifetime(provider_sig: &Signature, form: &DispatchForm) -> Option<syn::Lifetime> {
    let (DispatchForm::Ref(Some(lifetime)) | DispatchForm::Mut(Some(lifetime))) = form else {
        return None;
    };

    let declared =
        provider_sig.generics.params.iter().any(
            |param| matches!(param, GenericParam::Lifetime(param) if &param.lifetime == lifetime),
        );

    (!declared).then(|| lifetime.clone())
}

/// Whether `lifetime` appears in `signature` outside its input at `marked_index`: in its generics,
/// another input, or its output.
///
/// Postcondition: `false` exactly when every occurrence of `lifetime` is inside the marked input,
/// so a walk that replaces that input with its extractor no longer names `lifetime`.
fn names_lifetime_outside(
    signature: &Signature,
    marked_index: usize,
    lifetime: &syn::Lifetime,
) -> bool {
    let mut finder = FindLifetime {
        lifetime,
        found: false,
    };

    finder.visit_generics(&signature.generics);

    for (index, input) in signature.inputs.iter().enumerate() {
        if index != marked_index {
            finder.visit_fn_arg(input);
        }
    }

    finder.visit_return_type(&signature.output);
    finder.found
}

struct FindLifetime<'a> {
    lifetime: &'a syn::Lifetime,
    found: bool,
}

impl<'ast> Visit<'ast> for FindLifetime<'_> {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        if lifetime == self.lifetime {
            self.found = true;
        }
    }
}

/// Makes `walk_lifetime` the lifetime of the marked borrow in the walk's signature.
///
/// Precondition: `method_lifetime` is the method's own lifetime parameter that the marked borrow
/// names, as `'a` in `fn f<'a>(&'a self)`, or `None`.
///
/// Postcondition: `method_lifetime`, when given, is removed from the signature's generics and
/// replaced by `walk_lifetime` throughout; and under a borrowed receiver, named or not, each
/// elided lifetime in the output, which the receiver's elision gives the receiver's lifetime,
/// becomes `walk_lifetime`. Other signatures are unchanged.
fn tie_walk_lifetime(
    signature: &mut Signature,
    method_lifetime: Option<&syn::Lifetime>,
    form: &DispatchForm,
    position: &DispatchPosition,
    walk_lifetime: &syn::Lifetime,
) {
    if !form.is_borrowed() {
        return;
    }

    if let Some(lifetime) = method_lifetime {
        signature.generics.params = signature
            .generics
            .params
            .iter()
            .filter(|param| {
                !matches!(param, GenericParam::Lifetime(param) if &param.lifetime == lifetime)
            })
            .cloned()
            .collect();

        RenameLifetime {
            from: lifetime,
            to: walk_lifetime,
        }
        .visit_signature_mut(signature);
    }

    if *position == DispatchPosition::Receiver {
        NameElidedLifetimes { to: walk_lifetime }.visit_return_type_mut(&mut signature.output);
    }
}

/// Replaces one lifetime with another.
struct RenameLifetime<'a> {
    from: &'a syn::Lifetime,
    to: &'a syn::Lifetime,
}

impl VisitMut for RenameLifetime<'_> {
    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        if lifetime == self.from {
            *lifetime = self.to.clone();
        }
    }
}

/// Names each elided reference lifetime and each `'_`, except inside the arguments of an `Fn`-style
/// bound or a bare `fn` type, whose elided lifetimes those types bind themselves.
struct NameElidedLifetimes<'a> {
    to: &'a syn::Lifetime,
}

impl VisitMut for NameElidedLifetimes<'_> {
    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
        if reference.lifetime.is_none() {
            reference.lifetime = Some(self.to.clone());
        }

        visit_mut::visit_type_reference_mut(self, reference);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        if lifetime.ident == "_" {
            *lifetime = self.to.clone();
        }
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _arguments: &mut syn::ParenthesizedGenericArguments,
    ) {
    }

    fn visit_type_bare_fn_mut(&mut self, _bare_fn: &mut syn::TypeBareFn) {}
}

fn positional_ident(index: usize) -> Ident {
    format_ident!("__arg_{}__", index)
}

/// The signature with every input but the extractor at `marked_index` bound to `_`.
fn unused_inputs(signature: &Signature, marked_index: usize) -> Signature {
    let mut signature = signature.clone();

    for (index, input) in signature.inputs.iter_mut().enumerate() {
        if index != marked_index
            && let FnArg::Typed(argument) = input
        {
            *argument.pat = Pat::Wild(syn::PatWild {
                attrs: Vec::new(),
                underscore_token: Default::default(),
            });
        }
    }

    signature
}

/// The output of an asynchronous method: its declared output for an `async fn`, or `X` for a
/// method that returns `impl Future<Output = X>`; `None` for any other method.
fn future_output(signature: &Signature) -> Option<Type> {
    let declared: Type = match &signature.output {
        ReturnType::Default => syn::parse_quote!(()),
        ReturnType::Type(_, ty) => (**ty).clone(),
    };

    if signature.asyncness.is_some() {
        return Some(declared);
    }

    let Type::ImplTrait(impl_trait) = &declared else {
        return None;
    };

    impl_trait.bounds.iter().find_map(|bound| {
        let TypeParamBound::Trait(trait_bound) = bound else {
            return None;
        };
        let segment = trait_bound.path.segments.last()?;
        if segment.ident != "Future" {
            return None;
        }
        let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
            return None;
        };
        arguments.args.iter().find_map(|argument| match argument {
            GenericArgument::AssocType(assoc) if assoc.ident == "Output" => Some(assoc.ty.clone()),
            _ => None,
        })
    })
}

/// The generics with each type parameter's inline bounds moved to the `where` clause, so every
/// bound that mentions the dispatched type is a `where` predicate.
fn bounds_to_where_clause(generics: &Generics) -> Generics {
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
struct ReplaceSelfAssocTypes<'a> {
    assoc_types: &'a [(Ident, Ident)],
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
