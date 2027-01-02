use syn::visit::{self, Visit};
use syn::{
    Error, FnArg, GenericParam, Ident, ItemTrait, ReturnType, TraitItem, TraitItemConst,
    TraitItemFn, Type,
};

use crate::types::dispatch::{
    DispatchMethodRecord, DispatchPosition, DispatchRecords, DispatchTarget, DispatchedTypeUse,
    find_dispatched_type, first_use_in_bounds,
};

/// The macro whose rejections [`validate_dispatch`] words, so each message names the attribute
/// its user wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchMacro {
    /// `#[derive_dispatch]` on a component, whose methods mark their dispatched value with
    /// `#[dispatch]`.
    DeriveDispatch,
    /// `#[derive_dyn_dispatch]` on a component, whose methods mark the argument that can be a
    /// trait object with `#[dispatch]`.
    DeriveDynDispatch,
    /// `#[cgp_auto_dispatch]` on a plain trait, whose methods dispatch on their receiver.
    AutoDispatch,
}

impl DispatchMacro {
    /// The attribute as the user writes it, in backticks.
    pub fn attribute(self) -> &'static str {
        match self {
            DispatchMacro::DeriveDispatch => "`#[derive_dispatch]`",
            DispatchMacro::DeriveDynDispatch => "`#[derive_dyn_dispatch]`",
            DispatchMacro::AutoDispatch => "`#[cgp_auto_dispatch]`",
        }
    }

    /// The value each method dispatches on, as a message names it.
    fn dispatched_value(self) -> &'static str {
        match self {
            DispatchMacro::DeriveDispatch | DispatchMacro::DeriveDynDispatch => {
                "the `#[dispatch]` value"
            }
            DispatchMacro::AutoDispatch => "the receiver",
        }
    }

    /// Why no impl can serve a use of the dispatched type outside the dispatched value.
    fn outside_reason(self) -> &'static str {
        match self {
            DispatchMacro::DeriveDynDispatch => "which a trait object does not reveal",
            DispatchMacro::DeriveDispatch | DispatchMacro::AutoDispatch => {
                "which a variant's payload could not satisfy"
            }
        }
    }

    /// Why no impl can serve an associated const.
    fn associated_const_reason(self) -> &'static str {
        match self {
            DispatchMacro::DeriveDynDispatch => "which a dyn-compatible trait cannot have",
            DispatchMacro::DeriveDispatch | DispatchMacro::AutoDispatch => {
                "since nothing makes the variants agree on its value"
            }
        }
    }
}

/// Rejects every associated const of `item_trait`, which no dispatch can serve.
///
/// Postcondition: `Ok` exactly when `item_trait` declares no associated const; otherwise the
/// error is spanned on the first one.
pub fn reject_associated_consts(item_trait: &ItemTrait, macro_: DispatchMacro) -> syn::Result<()> {
    for item in &item_trait.items {
        if let TraitItem::Const(item_const) = item {
            return Err(associated_const_error(item_const, macro_));
        }
    }

    Ok(())
}

/// The rejection of the associated const `item_const`, worded for `macro_` and spanned on its
/// name.
pub fn associated_const_error(item_const: &TraitItemConst, macro_: DispatchMacro) -> Error {
    Error::new_spanned(
        &item_const.ident,
        format!(
            "{} cannot serve a trait with an associated const, {}",
            macro_.attribute(),
            macro_.associated_const_reason()
        ),
    )
}

/// Rejects the shapes of a dispatched trait that no dispatch can serve, whichever macro recorded
/// its methods, with messages worded for `macro_`.
///
/// Precondition: `records` has a record of each method of `item_trait`, with the target and the
/// associated types that `item_trait` gives them.
///
/// Postcondition: `Ok` exactly when `item_trait` declares no associated const, and the
/// dispatched type appears neither in a method's signature outside its marked value nor in its
/// generic bounds and `where` clause, apart from a `where Self: Sized` under
/// `#[cgp_auto_dispatch]`, nor in an associated type's bounds, as
/// [`find_dispatched_type`] classifies each type with the trait's own associated types; the
/// error names the first such place in that order.
pub fn validate_dispatch(
    item_trait: &ItemTrait,
    records: &DispatchRecords,
    macro_: DispatchMacro,
) -> syn::Result<()> {
    reject_associated_consts(item_trait, macro_)?;

    let methods = item_trait.items.iter().filter_map(|item| match item {
        TraitItem::Fn(method) => Some(method),
        _ => None,
    });

    for method in methods {
        check_method_elsewhere(
            method,
            records.method(&method.sig.ident)?,
            &records.target,
            &records.associated_types,
            macro_,
        )?;
    }

    for item in &item_trait.items {
        if let TraitItem::Type(item_type) = item
            && let Some(found) = first_use_in_bounds(
                &item_type.bounds,
                &records.target,
                &records.associated_types,
            )
        {
            return Err(dispatched_type_error(
                &found,
                &records.target,
                "an associated type's bounds",
                macro_,
            ));
        }
    }

    Ok(())
}

/// Rejects a use of the dispatched type in the rest of a method's signature.
fn check_method_elsewhere(
    method: &TraitItemFn,
    record: &DispatchMethodRecord,
    target: &DispatchTarget,
    associated_types: &[Ident],
    macro_: DispatchMacro,
) -> syn::Result<()> {
    let mut types = Vec::new();

    for (index, input) in method.sig.inputs.iter().enumerate() {
        if let FnArg::Typed(argument) = input
            && record.position != DispatchPosition::Argument(index)
        {
            types.push(&*argument.ty);
        }
    }

    if let ReturnType::Type(_, return_type) = &method.sig.output {
        types.push(return_type);
    }

    for ty in types {
        if let Some(found) = find_dispatched_type(ty, target, associated_types) {
            return Err(dispatched_type_error(
                &found,
                target,
                &format!("the method `{}`'s signature", method.sig.ident),
                macro_,
            ));
        }
    }

    let mut bound_types = BoundTypes { types: Vec::new() };

    for param in &method.sig.generics.params {
        if let GenericParam::Type(type_param) = param {
            bound_types.visit_type_param(type_param);
        }
    }

    if let Some(where_clause) = &method.sig.generics.where_clause {
        for predicate in &where_clause.predicates {
            // A plain trait's walk keeps `Self: Sized` on a method, where `Self` is a sized
            // step of the walk, and each payload meets it as a sized type.
            if macro_ == DispatchMacro::AutoDispatch && is_self_sized(predicate) {
                continue;
            }
            bound_types.visit_where_predicate(predicate);
        }
    }

    for ty in &bound_types.types {
        if let Some(found) = find_dispatched_type(ty, target, associated_types) {
            return Err(dispatched_type_error(
                &found,
                target,
                &format!("the method `{}`'s bounds", method.sig.ident),
                macro_,
            ));
        }
    }

    Ok(())
}

/// Whether `predicate` is exactly `Self: Sized`.
fn is_self_sized(predicate: &syn::WherePredicate) -> bool {
    let syn::WherePredicate::Type(predicate) = predicate else {
        return false;
    };

    let bounds_self = matches!(&predicate.bounded_ty, Type::Path(path)
        if path.qself.is_none() && path.path.is_ident("Self"));
    let only_sized = predicate.bounds.len() == 1
        && matches!(predicate.bounds.first(), Some(syn::TypeParamBound::Trait(bound))
            if bound.lifetimes.is_none()
                && matches!(bound.modifier, syn::TraitBoundModifier::None)
                && bound.path.is_ident("Sized"));

    predicate.lifetimes.is_none() && bounds_self && only_sized
}

/// Collects the types a method's generic bounds and `where` clause name.
struct BoundTypes {
    types: Vec<Type>,
}

impl<'ast> Visit<'ast> for BoundTypes {
    fn visit_type(&mut self, ty: &'ast Type) {
        self.types.push(ty.clone());
    }

    fn visit_where_predicate(&mut self, predicate: &'ast syn::WherePredicate) {
        visit::visit_where_predicate(self, predicate);
    }
}

/// The error for a use of the dispatched type at `place`, worded for `macro_`.
fn dispatched_type_error(
    found: &DispatchedTypeUse,
    target: &DispatchTarget,
    place: &str,
    macro_: DispatchMacro,
) -> Error {
    match found {
        DispatchedTypeUse::Dispatched(ty) => {
            let name = match target {
                DispatchTarget::Receiver => "`Self`".to_owned(),
                DispatchTarget::TypeParam(param) => format!("`{param}`"),
            };
            Error::new_spanned(
                ty,
                format!(
                    "{place} names the dispatched type {name} outside {}, {}",
                    macro_.dispatched_value(),
                    macro_.outside_reason()
                ),
            )
        }
        DispatchedTypeUse::HandWrittenSelfType(ty) => Error::new_spanned(
            ty,
            match macro_ {
                // `#[derive_dyn_dispatch]` never dispatches on `Self`, since its marker pass
                // refuses a marked receiver.
                DispatchMacro::DeriveDispatch | DispatchMacro::DeriveDynDispatch => format!(
                    "{place} projects a supertrait's associated type on `Self` by hand; import it \
                     with `#[use_type]`, so `#[derive_dispatch]` can require each payload to share \
                     it"
                ),
                DispatchMacro::AutoDispatch => format!(
                    "{place} projects a supertrait's associated type on `Self`, which \
                     `#[cgp_auto_dispatch]` cannot require each payload to share"
                ),
            },
        ),
    }
}
