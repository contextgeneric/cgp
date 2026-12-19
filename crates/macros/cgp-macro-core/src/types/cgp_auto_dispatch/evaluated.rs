use syn::{Item, ItemImpl, ItemTrait};

/// The items `#[cgp_auto_dispatch]` emits for a trait.
pub struct EvaluatedCgpAutoDispatch {
    /// The annotated trait, emitted unchanged.
    pub item_trait: ItemTrait,
    /// The hidden helper and walk traits with their impls.
    pub dispatch_items: Vec<Item>,
    /// The impl of the trait for every extensible enum whose payloads implement it.
    pub blanket_impl: ItemImpl,
}

impl EvaluatedCgpAutoDispatch {
    /// The items in their emitted order: the trait, the walks, and the blanket impl.
    pub fn to_items(&self) -> Vec<Item> {
        let mut items = vec![Item::Trait(self.item_trait.clone())];
        items.extend(self.dispatch_items.iter().cloned());
        items.push(Item::Impl(self.blanket_impl.clone()));
        items
    }
}
