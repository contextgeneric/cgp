use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Attribute, Error, FnArg, GenericParam, Ident, ItemTrait, ReturnType, TraitItem, TraitItemFn,
    Type, TypeReference, WherePredicate,
};

use crate::types::attributes::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchRecords, DispatchTarget,
    DispatchedTypeUse, find_dispatched_type, first_use_in_bounds,
};

/// Removes every `#[dispatch]` marker from a `#[derive_dispatch]` trait, records each one, and
/// rejects the trait shapes that `UseDispatch` cannot implement.
///
/// Precondition: `item_trait` is the trait as the user wrote it, after its own CGP attributes are
/// parsed off and before `#[use_type]` rewrites it, so each error points at the user's source;
/// `imported_types` holds the own name of each associated type that the trait imports with
/// `#[use_type]`, such as `Error` for `HasErrorType.{Error as Failure}`.
///
/// Postcondition: on `Ok((stripped, records))`, `stripped` is `item_trait` with every
/// `#[dispatch]` attribute removed and nothing else changed, and `records` satisfies the
/// invariant of [`DispatchRecords`], with `imported_types` copied under receiver dispatch.
///
/// Errors: a trait without methods; an associated const; a method with no marker or with two; a
/// `#[dispatch]` with arguments; a marked argument whose type is not `P`, `&P`, or `&mut P` for a
/// type parameter `P` of the trait; a typed receiver such as `self: Box<Self>`; methods that
/// dispatch on the receiver and on an argument, or on two parameters; the dispatched type
/// anywhere else in a method's signature or `where` clause or in an associated type's bounds;
/// and, under receiver dispatch, a supertrait's associated type projected on `Self` by hand.
pub fn extract_dispatch(
    item_trait: &ItemTrait,
    imported_types: &[Ident],
) -> syn::Result<(ItemTrait, DispatchRecords)> {
    let mut stripped = item_trait.clone();

    let associated_types: Vec<Ident> = item_trait
        .items
        .iter()
        .filter_map(|item| match item {
            TraitItem::Type(item_type) => Some(item_type.ident.clone()),
            _ => None,
        })
        .collect();

    let trait_type_params: Vec<Ident> = item_trait
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Type(type_param) => Some(type_param.ident.clone()),
            _ => None,
        })
        .collect();

    let mut target: Option<DispatchTarget> = None;
    let mut methods = Vec::new();

    for item in &mut stripped.items {
        match item {
            TraitItem::Const(item_const) => {
                return Err(Error::new_spanned(
                    &item_const.ident,
                    "`#[derive_dispatch]` cannot serve a trait with an associated const, since \
                     nothing makes the variants agree on its value",
                ));
            }
            TraitItem::Fn(method) => {
                let (record, method_target, marker_span) =
                    extract_method_marker(method, &trait_type_params)?;

                match &target {
                    None => target = Some(method_target),
                    Some(existing) if existing != &method_target => {
                        return Err(Error::new(
                            marker_span,
                            "every method of a `#[derive_dispatch]` trait must dispatch on the \
                             same type: mark the receiver in every method, or an argument of the \
                             same type parameter in every method",
                        ));
                    }
                    Some(_) => {}
                }

                methods.push((record, method.clone()));
            }
            _ => {}
        }
    }

    let Some(target) = target else {
        return Err(Error::new_spanned(
            &item_trait.ident,
            "`#[derive_dispatch]` needs at least one method, each with one `#[dispatch]` marker \
             on its receiver or on one argument",
        ));
    };

    for (record, method) in &methods {
        check_method_elsewhere(method, record, &target, &associated_types)?;
    }

    for item in &item_trait.items {
        if let TraitItem::Type(item_type) = item
            && let Some(found) = first_use_in_bounds(&item_type.bounds, &target, &associated_types)
        {
            return Err(dispatched_type_error(
                &found,
                &target,
                "an associated type's bounds",
            ));
        }
    }

    let imported_types = match target {
        DispatchTarget::Receiver => imported_types.to_vec(),
        DispatchTarget::TypeParam(_) => Vec::new(),
    };

    let records = DispatchRecords {
        target,
        methods: methods.into_iter().map(|(record, _)| record).collect(),
        associated_types,
        imported_types,
    };

    Ok((stripped, records))
}

/// Rejects a `#[dispatch]` marker on a trait that lacks `#[derive_dispatch]`.
///
/// Postcondition: `Ok` exactly when no receiver or argument of any method of `item_trait` carries
/// an attribute whose path is `dispatch`.
pub fn reject_stray_dispatch_markers(item_trait: &ItemTrait) -> syn::Result<()> {
    for item in &item_trait.items {
        if let TraitItem::Fn(method) = item {
            for input in &method.sig.inputs {
                if let Some(marker) = input_attrs(input).iter().find(|attr| is_marker(attr)) {
                    return Err(Error::new_spanned(
                        marker,
                        "`#[dispatch]` marks the dispatched value of a `#[derive_dispatch]` \
                         component; add `#[derive_dispatch]` to the trait",
                    ));
                }
            }
        }
    }

    Ok(())
}

fn is_marker(attr: &Attribute) -> bool {
    attr.path().is_ident("dispatch")
}

fn input_attrs(input: &FnArg) -> &[Attribute] {
    match input {
        FnArg::Receiver(receiver) => &receiver.attrs,
        FnArg::Typed(argument) => &argument.attrs,
    }
}

fn input_attrs_mut(input: &mut FnArg) -> &mut Vec<Attribute> {
    match input {
        FnArg::Receiver(receiver) => &mut receiver.attrs,
        FnArg::Typed(argument) => &mut argument.attrs,
    }
}

/// Removes the one marker of `method` and records it, with the target it implies and the
/// marker's span for a later mismatch error.
fn extract_method_marker(
    method: &mut TraitItemFn,
    trait_type_params: &[Ident],
) -> syn::Result<(DispatchMethodRecord, DispatchTarget, proc_macro2::Span)> {
    let method_type_params: Vec<Ident> = method
        .sig
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Type(type_param) => Some(type_param.ident.clone()),
            _ => None,
        })
        .collect();

    let mut found: Option<(
        DispatchPosition,
        DispatchForm,
        DispatchTarget,
        proc_macro2::Span,
    )> = None;
    let mut argument_index = 0;

    for input in &mut method.sig.inputs {
        let attrs = input_attrs_mut(input);
        let mut markers = Vec::new();
        attrs.retain(|attr| {
            if is_marker(attr) {
                markers.push(attr.clone());
                false
            } else {
                true
            }
        });

        let is_receiver = matches!(input, FnArg::Receiver(_));

        if let FnArg::Receiver(receiver) = &*input
            && receiver.colon_token.is_some()
        {
            return Err(Error::new_spanned(
                receiver,
                "`#[derive_dispatch]` accepts only the receivers `self`, `&self`, and `&mut self`, \
                 not a typed receiver such as `self: Box<Self>`",
            ));
        }

        for marker in &markers {
            if !matches!(marker.meta, syn::Meta::Path(_)) {
                return Err(Error::new_spanned(
                    marker,
                    "`#[dispatch]` takes no arguments",
                ));
            }

            if found.is_some() {
                return Err(Error::new_spanned(
                    marker,
                    format!(
                        "the method `{}` has more than one `#[dispatch]` marker; mark exactly one \
                         receiver or argument",
                        method.sig.ident
                    ),
                ));
            }

            let span = marker.span();

            let (position, form, target) = match &*input {
                FnArg::Receiver(receiver) => {
                    let form = match (&receiver.reference, &receiver.mutability) {
                        (None, _) => DispatchForm::Owned,
                        (Some((_, lifetime)), Some(_)) => DispatchForm::Mut(lifetime.clone()),
                        (Some((_, lifetime)), None) => DispatchForm::Ref(lifetime.clone()),
                    };
                    (DispatchPosition::Receiver, form, DispatchTarget::Receiver)
                }
                FnArg::Typed(argument) => {
                    let (form, param) =
                        classify_argument(&argument.ty, trait_type_params, &method_type_params)
                            .ok_or_else(|| {
                                Error::new_spanned(
                                    &argument.ty,
                                    "a `#[dispatch]` argument must have the type `P`, `&P`, or \
                                     `&mut P` for a type parameter `P` of the trait",
                                )
                            })?;
                    (
                        DispatchPosition::Argument(argument_index),
                        form,
                        DispatchTarget::TypeParam(param),
                    )
                }
            };

            found = Some((position, form, target, span));
        }

        if !is_receiver {
            argument_index += 1;
        }
    }

    let Some((position, form, target, span)) = found else {
        return Err(Error::new_spanned(
            &method.sig.ident,
            format!(
                "the method `{}` of a `#[derive_dispatch]` trait needs one `#[dispatch]` marker on \
                 its receiver or on one argument",
                method.sig.ident
            ),
        ));
    };

    let record = DispatchMethodRecord {
        ident: method.sig.ident.clone(),
        position,
        form,
    };

    Ok((record, target, span))
}

/// The form and the type parameter of a marked argument's type, or `None` when the type is not
/// `P`, `&P`, or `&mut P` for a type parameter of the trait that the method does not shadow.
///
/// Postcondition: parentheses and invisible groups around the type, or around `P` inside its
/// reference, are read through, so `(P)`, `&(P)`, and a `macro_rules!` `$t:ty` fragment for any
/// of the three forms classify as the form without them.
fn classify_argument(
    ty: &Type,
    trait_type_params: &[Ident],
    method_type_params: &[Ident],
) -> Option<(DispatchForm, Ident)> {
    let is_param = |ty: &Type| -> Option<Ident> {
        let Type::Path(type_path) = without_groups(ty) else {
            return None;
        };
        let ident = type_path.path.get_ident()?;
        (type_path.qself.is_none()
            && trait_type_params.contains(ident)
            && !method_type_params.contains(ident))
        .then(|| ident.clone())
    };

    match ty {
        Type::Reference(TypeReference {
            lifetime,
            mutability,
            elem,
            ..
        }) => {
            let param = is_param(elem)?;
            let form = if mutability.is_some() {
                DispatchForm::Mut(lifetime.clone())
            } else {
                DispatchForm::Ref(lifetime.clone())
            };
            Some((form, param))
        }
        Type::Paren(paren) => classify_argument(&paren.elem, trait_type_params, method_type_params),
        // A `$t:ty` fragment of a `macro_rules!` macro arrives in an invisible group.
        Type::Group(group) => classify_argument(&group.elem, trait_type_params, method_type_params),
        _ => Some((DispatchForm::Owned, is_param(ty)?)),
    }
}

/// `ty` without the parentheses and invisible groups around it.
fn without_groups(ty: &Type) -> &Type {
    match ty {
        Type::Paren(paren) => without_groups(&paren.elem),
        Type::Group(group) => without_groups(&group.elem),
        _ => ty,
    }
}

/// Rejects a use of the dispatched type in the rest of a method's signature.
fn check_method_elsewhere(
    method: &TraitItemFn,
    record: &DispatchMethodRecord,
    target: &DispatchTarget,
    associated_types: &[Ident],
) -> syn::Result<()> {
    let mut types = Vec::new();
    let mut argument_index = 0;

    for input in &method.sig.inputs {
        if let FnArg::Typed(argument) = input {
            if record.position != DispatchPosition::Argument(argument_index) {
                types.push(&*argument.ty);
            }
            argument_index += 1;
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
            bound_types.visit_where_predicate(predicate);
        }
    }

    for ty in &bound_types.types {
        if let Some(found) = find_dispatched_type(ty, target, associated_types) {
            return Err(dispatched_type_error(
                &found,
                target,
                &format!("the method `{}`'s bounds", method.sig.ident),
            ));
        }
    }

    Ok(())
}

/// Collects the types a method's generic bounds and `where` clause name.
struct BoundTypes {
    types: Vec<Type>,
}

impl<'ast> Visit<'ast> for BoundTypes {
    fn visit_type(&mut self, ty: &'ast Type) {
        self.types.push(ty.clone());
    }

    fn visit_where_predicate(&mut self, predicate: &'ast WherePredicate) {
        visit::visit_where_predicate(self, predicate);
    }
}

fn dispatched_type_error(found: &DispatchedTypeUse, target: &DispatchTarget, place: &str) -> Error {
    match found {
        DispatchedTypeUse::Dispatched(ty) => {
            let name = match target {
                DispatchTarget::Receiver => "`Self`".to_owned(),
                DispatchTarget::TypeParam(param) => format!("`{param}`"),
            };
            Error::new_spanned(
                ty,
                format!(
                    "{place} names the dispatched type {name} outside the `#[dispatch]` value, \
                     which a variant's payload could not satisfy"
                ),
            )
        }
        DispatchedTypeUse::HandWrittenSelfType(ty) => Error::new_spanned(
            ty,
            format!(
                "{place} projects a supertrait's associated type on `Self` by hand; import it with \
                 `#[use_type]`, so `#[derive_dispatch]` can require each payload to share it"
            ),
        ),
    }
}
