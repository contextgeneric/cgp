use syn::{Error, Ident, Item, ItemTrait};

use super::shape::*;
use super::walk::*;
use crate::types::dispatch::{DispatchEntry, DispatchRecords, DispatchSpec, DispatchTarget};

/// The items generated for one dispatched trait: a `#[derive_dispatch]` component or a
/// `#[cgp_auto_dispatch]` trait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchItems {
    /// The hidden helper and walk traits with their impls, in order: one helper per associated
    /// type, then one walk per method.
    pub items: Vec<Item>,
    /// What the impl that starts the walks needs, apart from its header: the `UseDispatch` impl of
    /// a component's provider trait, or a plain trait's blanket impl.
    pub entry: DispatchEntry,
}

/// Generates the walk for a component that dispatches on an argument of type parameter `P`.
///
/// Precondition: `records` came from `extract_dispatch` on the trait that `consumer_trait` and
/// `provider_trait` derive from, with a `TypeParam(P)` target; `provider_trait` takes each
/// method's arguments in the consumer trait's order, its receiver first as the context argument.
///
/// Postcondition: one helper trait with its `Either` impl per associated type, then one walk
/// trait with its `Either` and `Void` impls per method, in the trait's order, and the entry of
/// the `UseDispatch` impl, whose method `m` calls `m`'s walk with the marked argument's extractor
/// in its place and every other argument by position. The `Either` impl of a walk calls `__Inner__`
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

    // Argument dispatch reads no context, so `param` stands in for it.
    let spec = DispatchSpec::for_component(provider_trait, consumer_trait, records, param)?;
    build_dispatch_items(&spec)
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
/// payload as the context, and the entry reads the extractor from the context.
/// Each type in `records.imported_types` that a method's signature projects on the context, as
/// `<__Context__ as Tr>::X`, becomes a walk parameter such as `__X__`. The `Either` impl requires
/// the payload to share it through `__Value__: Tr<X = __X__>`, and the entry sets it to the
/// context's projection.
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

    let spec = DispatchSpec::for_component(provider_trait, consumer_trait, records, context_ident)?;
    build_dispatch_items(&spec)
}

/// The items for the trait that `spec` describes: one helper trait with its `Either` impl per
/// associated type, then one walk trait with its `Either` and `Void` impls per method, in order,
/// and the entry of the impl that starts the walks.
pub fn build_dispatch_items(spec: &DispatchSpec) -> syn::Result<DispatchItems> {
    let shape = TraitShape::new(spec)?;

    let mut items = Vec::new();

    for assoc_type in spec.associated_types() {
        items.extend(shape.to_assoc_helper(&assoc_type.ident)?);
    }

    let mut walks = Vec::new();

    for method in spec.methods() {
        let walk = MethodWalk::new(&shape, method);
        items.extend(walk.to_items(&shape)?);
        walks.push(walk);
    }

    let entry = shape.to_entry(&walks)?;

    Ok(DispatchItems { items, entry })
}
