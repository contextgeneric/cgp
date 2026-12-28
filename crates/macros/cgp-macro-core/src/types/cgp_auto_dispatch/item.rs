use syn::visit::Visit;
use syn::{Error, Ident, ItemTrait, TraitItem, TraitItemFn, TraitItemType, Type, TypePath};

use crate::types::cgp_auto_dispatch::PreprocessedCgpAutoDispatch;
use crate::types::dispatch::{
    DispatchMacro, associated_const_error, receiver_record, self_projection,
};

/// Raw input stage: the annotated trait. First stage of the `#[cgp_auto_dispatch]` pipeline.
pub struct ItemCgpAutoDispatch {
    /// The annotated trait.
    pub item_trait: ItemTrait,
}

impl ItemCgpAutoDispatch {
    /// Checks that every trait item is a method or an associated type that the macro can
    /// dispatch, yielding the next stage.
    ///
    /// Errors, in this order:
    ///
    /// - a trait `where` clause that names one of the trait's own associated types;
    /// - then, at the first item that has one: an associated const; an associated type with
    ///   generic parameters or a `where` clause; an item other than a method or an associated
    ///   type; a method with a missing or typed receiver; and a method that projects a type on
    ///   `Self` through another trait, as `<Self as Other>::X`;
    /// - then a trait without methods, whose blanket impl would cover an enum whatever its payloads
    ///   implement, since each bound on a payload comes from a method's walk.
    ///
    /// `syn` already rejects a receiver after a method's first input.
    pub fn preprocess(&self) -> syn::Result<PreprocessedCgpAutoDispatch> {
        check_where_clause(&self.item_trait)?;

        let mut has_method = false;

        for item in &self.item_trait.items {
            match item {
                TraitItem::Fn(method) => {
                    receiver_record(method)?;
                    check_projections(method, &self.item_trait.ident)?;
                    has_method = true;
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

        if !has_method {
            return Err(Error::new_spanned(
                &self.item_trait.ident,
                "`#[cgp_auto_dispatch]` needs at least one method, since only a method makes it \
                 require the trait of each variant's payload",
            ));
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
/// `Self::Unit: Copy`. The enum's impl would then bound its own type, which overflows the trait
/// solver (`E0275`). The bound belongs on the associated type, as `type Unit: Copy`.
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

        let projected = self_projection(type_path).map(|projection| projection.assoc_ident);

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

        if let Some(projection) = self_projection(type_path)
            && projection
                .trait_ident
                .is_some_and(|trait_ident| trait_ident != self.trait_ident)
        {
            self.found = Some(Type::Path(type_path.clone()));
            return;
        }

        syn::visit::visit_type_path(self, type_path);
    }
}
