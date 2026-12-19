use syn::{Error, Ident, Item, ItemImpl, ItemTrait, TraitItem, TraitItemFn};

use super::projections::*;
use super::shape::*;
use super::walk::*;
use crate::types::dispatch::{DispatchRecords, DispatchTarget};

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
pub(super) fn build_dispatch_items(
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

pub(super) fn find_method<'a>(
    item_trait: &'a ItemTrait,
    ident: &Ident,
) -> syn::Result<&'a TraitItemFn> {
    item_trait
        .items
        .iter()
        .find_map(|item| match item {
            TraitItem::Fn(method) if &method.sig.ident == ident => Some(method),
            _ => None,
        })
        .ok_or_else(|| Error::new_spanned(ident, "the dispatch record names no such method"))
}
