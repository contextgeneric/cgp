use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Attribute, Generics, Ident, ItemTrait, Signature, TraitItem, TraitItemFn, TypeParamBound,
    Visibility,
};

use crate::types::dispatch::{
    DispatchCallee, DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchRecords,
    DispatchTarget, Projection, WalkNames, imported_projections,
};

/// What the dispatch walk needs to know about a trait, whatever the trait comes from.
///
/// Invariant: `methods` holds one entry per method of the trait, in the trait's order, each with
/// a marked index inside its signature's inputs and the form that the input at that index takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchSpec {
    prefix: Ident,
    vis: Visibility,
    generics: Generics,
    param: Ident,
    callee: DispatchCallee,
    associated_types: Vec<DispatchAssocType>,
    projections: Vec<Projection>,
    methods: Vec<DispatchMethodSpec>,
}

/// One associated type of the trait, which every variant must agree on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchAssocType {
    /// The associated type's name.
    pub ident: Ident,
    /// Its bounds, as the trait writes them.
    pub bounds: Punctuated<TypeParamBound, syn::token::Plus>,
    /// The walk parameter that stands for it, such as `__Unit__`.
    pub param: Ident,
}

/// One method of the trait, with the input it dispatches on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchMethodSpec {
    signature: Signature,
    form: DispatchForm,
    position: DispatchPosition,
    track_caller: Vec<Attribute>,
}

impl DispatchSpec {
    /// The specification of a `#[derive_dispatch]` component, read from its provider trait.
    ///
    /// Precondition: `records` came from `extract_dispatch` on the trait that `provider_trait`
    /// derives from, whose methods it has with the same inputs in the same order, the receiver as
    /// the context argument; `context_ident` names the provider trait's context parameter.
    ///
    /// Postcondition: the hidden traits take the provider trait's name and visibility; the walk
    /// dispatches on the target's type parameter, or on the context under receiver dispatch,
    /// where each type of `records.imported_types` that a method projects on the context is one
    /// of the projections; a matched variant calls the inner provider, with the records' target;
    /// the associated types are the provider trait's own that the records name, in its order,
    /// with their bounds; each method has the provider trait's signature, and its record's
    /// position and form.
    ///
    /// Errors: a method that `records` lacks.
    pub fn for_component(
        provider_trait: &ItemTrait,
        records: &DispatchRecords,
        context_ident: &Ident,
    ) -> syn::Result<Self> {
        let param = match &records.target {
            DispatchTarget::TypeParam(param) => param,
            DispatchTarget::Receiver => context_ident,
        };

        let mut names = WalkNames::new(&provider_trait.generics, param);

        let associated_types = provider_trait
            .items
            .iter()
            .filter_map(|item| match item {
                TraitItem::Type(assoc_type)
                    if records.associated_types.contains(&assoc_type.ident) =>
                {
                    Some(DispatchAssocType {
                        ident: assoc_type.ident.clone(),
                        bounds: assoc_type.bounds.clone(),
                        param: names.type_param(&assoc_type.ident),
                    })
                }
                _ => None,
            })
            .collect();

        let projections = match &records.target {
            DispatchTarget::TypeParam(_) => Vec::new(),
            DispatchTarget::Receiver => imported_projections(
                provider_trait,
                context_ident,
                &records.imported_types,
                &mut names,
            ),
        };

        Ok(Self {
            prefix: provider_trait.ident.clone(),
            vis: provider_trait.vis.clone(),
            generics: provider_trait.generics.clone(),
            param: param.clone(),
            callee: DispatchCallee::Provider {
                target: records.target.clone(),
            },
            associated_types,
            projections,
            methods: method_specs(provider_trait, records)?,
        })
    }

    /// The specification of a `#[cgp_auto_dispatch]` trait, read from the trait itself.
    ///
    /// Precondition: `records` came from
    /// [`receiver_records`](crate::types::dispatch::receiver_records) on `item_trait`, and
    /// [`validate_dispatch`](crate::types::dispatch::validate_dispatch) accepted the trait with
    /// them; the trait's `where` clause names none of its own associated types, which the
    /// `#[cgp_auto_dispatch]` preprocessing step rejects.
    ///
    /// Postcondition: the hidden traits take the trait's name and visibility; the walk dispatches
    /// on `__Variants__`, which the trait's generics do not name, so every generic of the trait
    /// passes to the walk unchanged, apart from each `Self` in the trait's `where` clause, which
    /// becomes `__Variants__`; a matched variant calls its payload's own impl of the trait;
    /// the associated types are the trait's own, in order, with their bounds; there are no
    /// projections; each method's signature is the trait's own, with its receiver as the marked
    /// input at index 0.
    ///
    /// Errors: a method that `records` lacks.
    pub fn for_plain_trait(item_trait: &ItemTrait, records: &DispatchRecords) -> syn::Result<Self> {
        let param = Ident::new("__Variants__", Span::call_site());
        let mut names = WalkNames::new(&item_trait.generics, &param);

        let associated_types = item_trait
            .items
            .iter()
            .filter_map(|item| match item {
                TraitItem::Type(assoc_type) => Some(DispatchAssocType {
                    ident: assoc_type.ident.clone(),
                    bounds: assoc_type.bounds.clone(),
                    param: names.type_param(&assoc_type.ident),
                }),
                _ => None,
            })
            .collect();

        // A trait-level `where Self: …` bounds every implementer, so it bounds the enum and,
        // through the walk, each payload, as a supertrait does.
        let mut generics = item_trait.generics.clone();
        if let Some(where_clause) = &mut generics.where_clause {
            let mut rename = RenameSelf { to: &param };
            for predicate in &mut where_clause.predicates {
                rename.visit_where_predicate_mut(predicate);
            }
        }

        Ok(Self {
            prefix: item_trait.ident.clone(),
            vis: item_trait.vis.clone(),
            generics,
            param,
            callee: DispatchCallee::OwnTrait,
            associated_types,
            projections: Vec::new(),
            methods: method_specs(item_trait, records)?,
        })
    }

    /// The name after which the hidden traits are named.
    pub fn prefix(&self) -> &Ident {
        &self.prefix
    }

    /// The hidden traits' visibility.
    pub fn vis(&self) -> &Visibility {
        &self.vis
    }

    /// The trait's generics, the dispatched parameter among them.
    pub fn generics(&self) -> &Generics {
        &self.generics
    }

    /// The dispatched type parameter, or a plain trait's `__Variants__`, which its generics do
    /// not name.
    pub fn param(&self) -> &Ident {
        &self.param
    }

    /// What a matched variant calls.
    pub fn callee(&self) -> &DispatchCallee {
        &self.callee
    }

    /// The trait's associated types that every variant must agree on.
    pub fn associated_types(&self) -> &[DispatchAssocType] {
        &self.associated_types
    }

    /// Under receiver dispatch, the imported types that the methods project on the context.
    pub fn projections(&self) -> &[Projection] {
        &self.projections
    }

    /// One entry per method, in the trait's order.
    pub fn methods(&self) -> &[DispatchMethodSpec] {
        &self.methods
    }
}

impl DispatchMethodSpec {
    /// The specification of `method`, which `record` describes.
    fn new(record: &DispatchMethodRecord, method: &TraitItemFn) -> Self {
        let track_caller = method
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("track_caller"))
            .cloned()
            .collect();

        Self {
            signature: method.sig.clone(),
            form: record.form.clone(),
            position: record.position.clone(),
            track_caller,
        }
    }

    /// The method's name.
    pub fn ident(&self) -> &Ident {
        &self.signature.ident
    }

    /// The method's signature, copied from the trait that the specification reads.
    pub fn signature(&self) -> &Signature {
        &self.signature
    }

    /// The index of the marked input among the signature's inputs.
    pub fn marked_index(&self) -> usize {
        self.position.index()
    }

    /// How the method takes the marked value.
    pub fn form(&self) -> &DispatchForm {
        &self.form
    }

    /// Where the marked value stands: the receiver or an argument.
    pub fn position(&self) -> &DispatchPosition {
        &self.position
    }

    /// The method's `#[track_caller]`, if any, which the walk method takes so that a caller's
    /// location passes through the walk.
    pub fn track_caller(&self) -> &[Attribute] {
        &self.track_caller
    }
}

/// Replaces the type `Self`, alone or as a path's first segment, with `to`.
struct RenameSelf<'a> {
    to: &'a Ident,
}

impl VisitMut for RenameSelf<'_> {
    fn visit_type_path_mut(&mut self, type_path: &mut syn::TypePath) {
        if type_path.qself.is_none()
            && type_path.path.leading_colon.is_none()
            && let Some(first) = type_path.path.segments.first_mut()
            && first.ident == "Self"
        {
            first.ident = self.to.clone();
        }

        visit_mut::visit_type_path_mut(self, type_path);
    }
}

/// The specification of each method of `item_trait`, in order, with its record from `records`.
fn method_specs(
    item_trait: &ItemTrait,
    records: &DispatchRecords,
) -> syn::Result<Vec<DispatchMethodSpec>> {
    item_trait
        .items
        .iter()
        .filter_map(|item| match item {
            TraitItem::Fn(method) => Some(method),
            _ => None,
        })
        .map(|method| {
            let record = records.method(&method.sig.ident)?;
            Ok(DispatchMethodSpec::new(record, method))
        })
        .collect()
}
