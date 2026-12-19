use syn::visit::Visit;
use syn::{Error, Ident, ItemTrait, TraitItem, TraitItemFn, TraitItemType, Type, TypePath};

use crate::types::cgp_auto_dispatch::PreprocessedCgpAutoDispatch;
use crate::types::dispatch::{DispatchMacro, associated_const_error, receiver_record};

/// Raw input stage: the annotated trait. First stage of the `#[cgp_auto_dispatch]` pipeline.
pub struct ItemCgpAutoDispatch {
    /// The annotated trait.
    pub item_trait: ItemTrait,
}

impl ItemCgpAutoDispatch {
    /// Checks that every trait item is a method or an associated type that the macro can
    /// dispatch, yielding the next stage.
    ///
    /// Errors: first, a trait `where` clause that names one of the trait's own associated types;
    /// then, at the first item that has one, an associated const; an associated type with generic
    /// parameters or a `where` clause; an item other than a method or an associated type; and, in
    /// a method, a missing or typed receiver, and a type projected on `Self` through another
    /// trait, as `<Self as Other>::X`. `syn` already rejects a receiver after a method's first
    /// input.
    pub fn preprocess(&self) -> syn::Result<PreprocessedCgpAutoDispatch> {
        check_where_clause(&self.item_trait)?;

        for item in &self.item_trait.items {
            match item {
                TraitItem::Fn(method) => {
                    receiver_record(method)?;
                    check_projections(method, &self.item_trait.ident)?;
                }
                TraitItem::Type(item_type) => check_associated_type(item_type)?,
                TraitItem::Const(item_const) => {
                    return Err(associated_const_error(
                        item_const,
                        DispatchMacro::AutoDispatch,
                    ));
                }
                _ => {
                    return Err(Error::new_spanned(
                        item,
                        "Only methods and associated types are allowed in a dispatch trait",
                    ));
                }
            }
        }

        Ok(PreprocessedCgpAutoDispatch {
            item_trait: self.item_trait.clone(),
        })
    }
}

/// Rejects an associated type with generic parameters or a `where` clause, whose helper trait
/// would have to take them.
fn check_associated_type(item_type: &TraitItemType) -> syn::Result<()> {
    if !item_type.generics.params.is_empty() || item_type.generics.where_clause.is_some() {
        return Err(Error::new_spanned(
            &item_type.generics,
            "`#[cgp_auto_dispatch]` cannot serve an associated type with generic parameters or a \
             `where` clause",
        ));
    }

    Ok(())
}

/// Rejects a trait `where` predicate that names one of the trait's own associated types, as
/// `Self::Unit: Copy`, since the enum's impl would bound its own type by itself; the bound
/// belongs on the associated type, as `type Unit: Copy`.
fn check_where_clause(item_trait: &ItemTrait) -> syn::Result<()> {
    let Some(where_clause) = &item_trait.generics.where_clause else {
        return Ok(());
    };

    let own_types: Vec<&Ident> = item_trait
        .items
        .iter()
        .filter_map(|item| match item {
            TraitItem::Type(item_type) => Some(&item_type.ident),
            _ => None,
        })
        .collect();

    let mut finder = OwnTypeFinder {
        own_types: &own_types,
        found: None,
    };

    for predicate in &where_clause.predicates {
        finder.visit_where_predicate(predicate);

        if let Some((ty, ident)) = finder.found.take() {
            return Err(Error::new_spanned(
                ty,
                format!(
                    "`#[cgp_auto_dispatch]` cannot serve a trait `where` clause that names the \
                     trait's own associated type `{ident}`; bound the associated type itself, as \
                     `type {ident}: …`"
                ),
            ));
        }
    }

    Ok(())
}

/// Finds the first `Self::X` or `<Self as Tr>::X` whose `X` is one of `own_types`.
struct OwnTypeFinder<'a> {
    own_types: &'a [&'a Ident],
    found: Option<(Type, Ident)>,
}

impl<'ast> Visit<'ast> for OwnTypeFinder<'_> {
    fn visit_type_path(&mut self, type_path: &'ast TypePath) {
        if self.found.is_some() {
            return;
        }

        let segments = &type_path.path.segments;
        let projected = match &type_path.qself {
            None if segments.len() == 2 && segments[0].ident == "Self" => Some(&segments[1].ident),
            Some(qself)
                if matches!(&*qself.ty, Type::Path(inner)
                    if inner.qself.is_none() && inner.path.is_ident("Self"))
                    && qself.position + 1 == segments.len() =>
            {
                segments.last().map(|segment| &segment.ident)
            }
            _ => None,
        };

        if let Some(ident) = projected
            && self.own_types.contains(&ident)
        {
            self.found = Some((Type::Path(type_path.clone()), ident.clone()));
            return;
        }

        syn::visit::visit_type_path(self, type_path);
    }
}

/// Rejects a type that `method` projects on `Self` through a trait other than `trait_ident`, as
/// `<Self as Other>::X`, which names a supertrait's type even when the trait has its own `X`.
fn check_projections(method: &TraitItemFn, trait_ident: &Ident) -> syn::Result<()> {
    let mut finder = OtherTraitProjection {
        trait_ident,
        found: None,
    };
    finder.visit_signature(&method.sig);

    match finder.found {
        Some(ty) => Err(Error::new_spanned(
            ty,
            format!(
                "the method `{}`'s signature projects a supertrait's associated type on `Self`, \
                 which `#[cgp_auto_dispatch]` cannot require each payload to share",
                method.sig.ident
            ),
        )),
        None => Ok(()),
    }
}

/// Finds the first `<Self as Tr>::X` whose `Tr` is not named `trait_ident`.
struct OtherTraitProjection<'a> {
    trait_ident: &'a Ident,
    found: Option<Type>,
}

impl<'ast> Visit<'ast> for OtherTraitProjection<'_> {
    fn visit_type_path(&mut self, type_path: &'ast TypePath) {
        if self.found.is_some() {
            return;
        }

        if let Some(qself) = &type_path.qself
            && matches!(&*qself.ty, Type::Path(inner)
                if inner.qself.is_none() && inner.path.is_ident("Self"))
            && qself.position >= 1
            && type_path
                .path
                .segments
                .iter()
                .nth(qself.position - 1)
                .is_some_and(|segment| &segment.ident != self.trait_ident)
        {
            self.found = Some(Type::Path(type_path.clone()));
            return;
        }

        syn::visit::visit_type_path(self, type_path);
    }
}
