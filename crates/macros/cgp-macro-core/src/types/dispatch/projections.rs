use syn::visit_mut::{self, VisitMut};
use syn::{Ident, ItemTrait, Signature, TraitItem, Type};

use crate::types::dispatch::WalkNames;

/// An imported type that a receiver-dispatched trait projects on its context, such as
/// `<__Context__ as HasErrorType>::Error`, which every payload must share with the enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    /// The projection as the provider trait writes it.
    pub ty: Type,
    /// The trait it projects through, such as `HasErrorType`.
    pub trait_path: syn::Path,
    /// The associated type, such as `Error`.
    pub assoc_ident: Ident,
    /// The walk parameter that stands for it, such as `__Error__`.
    pub param: Ident,
}

/// The projections on `context_ident` of the types in `imported_types` that the provider
/// trait's methods name, each once, in the order of first use.
///
/// Postcondition: each projection's parameter is the one that `names` gives its associated type.
pub fn imported_projections(
    provider_trait: &ItemTrait,
    context_ident: &Ident,
    imported_types: &[Ident],
    names: &mut WalkNames,
) -> Vec<Projection> {
    let mut collector = ProjectionCollector {
        context_ident,
        imported_types,
        names,
        projections: Vec::new(),
    };

    for item in &provider_trait.items {
        if let TraitItem::Fn(method) = item {
            syn::visit::Visit::visit_signature(&mut collector, &method.sig);
        }
    }

    collector.projections
}

pub(super) struct ProjectionCollector<'a> {
    pub(super) context_ident: &'a Ident,
    pub(super) imported_types: &'a [Ident],
    pub(super) names: &'a mut WalkNames,
    pub(super) projections: Vec<Projection>,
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

                self.projections.push(Projection {
                    ty,
                    trait_path,
                    assoc_ident: assoc.ident.clone(),
                    param: self.names.type_param(&assoc.ident),
                });
            }

            return;
        }

        syn::visit::visit_type_path(self, type_path);
    }
}

/// Whether every use of `ty` in `signature` is the target of a reference, as in `&Name`, where
/// a type without a known size may stand.
pub(super) fn stands_behind_references(ty: &Type, signature: &Signature) -> bool {
    let mut finder = SizedUseFinder { ty, found: false };
    syn::visit::Visit::visit_signature(&mut finder, signature);
    !finder.found
}

/// Finds a use of `ty` that is not the target of a reference.
struct SizedUseFinder<'a> {
    ty: &'a Type,
    found: bool,
}

impl<'ast> syn::visit::Visit<'ast> for SizedUseFinder<'_> {
    fn visit_type(&mut self, ty: &'ast Type) {
        if ty == self.ty {
            self.found = true;
        } else if !matches!(ty, Type::Reference(reference) if &*reference.elem == self.ty) {
            syn::visit::visit_type(self, ty);
        }
    }
}

/// Replaces each projection with its walk parameter.
pub(super) struct ReplaceProjections<'a> {
    pub(super) projections: &'a [Projection],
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
