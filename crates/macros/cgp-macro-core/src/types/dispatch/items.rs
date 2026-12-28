use syn::{Ident, Item, ItemTrait};

use super::shape::*;
use super::walk::*;
use crate::types::dispatch::{DispatchEntry, DispatchRecords, DispatchSpec};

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

/// The items of a `#[derive_dispatch]` component, which dispatches on an argument of a type
/// parameter `P`, or on the enum that is its context.
///
/// Precondition: as for [`DispatchSpec::for_component`].
///
/// Postcondition: one helper trait with its `Either` impl per associated type, then one walk
/// trait with its `Either` and `Void` impls per method, in the trait's order, and the entry of
/// the `UseDispatch` impl, whose method `m` calls `m`'s walk with the marked input's extractor in
/// its place and every other argument by position. The `Either` impl of a walk calls `__Inner__`
/// on a matched payload with the other arguments unchanged, and passes the remainder and the
/// same arguments to the rest of the walk on a miss. A walk method carries the provider method's
/// `#[track_caller]` and no other attribute of it.
///
/// Under receiver dispatch, the context has the role of `P`: `__Inner__` is called with the
/// payload as the context. Each type in `records.imported_types` that a method's signature
/// projects on the context, as `<__Context__ as Tr>::X`, becomes a walk parameter such as
/// `__X__`. The `Either` impl requires the payload to share it through
/// `__Value__: Tr<X = __X__>`, and the entry sets it to the context's projection.
pub fn to_component_dispatch_items(
    provider_trait: &ItemTrait,
    records: &DispatchRecords,
    context_ident: &Ident,
) -> syn::Result<DispatchItems> {
    let spec = DispatchSpec::for_component(provider_trait, records, context_ident)?;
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
