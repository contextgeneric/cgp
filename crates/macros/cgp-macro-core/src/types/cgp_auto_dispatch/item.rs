use syn::{Error, GenericParam, ItemTrait, TraitItem, TraitItemFn};

use crate::types::cgp_auto_dispatch::PreprocessedCgpAutoDispatch;
use crate::types::dispatch::receiver_record;

/// Raw input stage: the annotated trait. First stage of the `#[cgp_auto_dispatch]` pipeline.
pub struct ItemCgpAutoDispatch {
    /// The annotated trait.
    pub item_trait: ItemTrait,
}

impl ItemCgpAutoDispatch {
    /// Checks that every trait item is a method the macro can dispatch, yielding the next stage.
    ///
    /// Errors, at the first item that has one: an item other than a method; then, in a method, a
    /// type or const generic parameter, and a missing or typed receiver. `syn` already rejects a
    /// receiver after a method's first input.
    pub fn preprocess(&self) -> syn::Result<PreprocessedCgpAutoDispatch> {
        for item in &self.item_trait.items {
            match item {
                TraitItem::Fn(method) => check_method(method)?,
                _ => {
                    return Err(Error::new_spanned(
                        item,
                        "Only function items are allowed in a dispatch trait",
                    ));
                }
            }
        }

        Ok(PreprocessedCgpAutoDispatch {
            item_trait: self.item_trait.clone(),
        })
    }
}

/// Rejects a method whose shape the macro cannot dispatch.
fn check_method(method: &TraitItemFn) -> syn::Result<()> {
    for generic_param in &method.sig.generics.params {
        if !matches!(generic_param, GenericParam::Lifetime(_)) {
            return Err(Error::new_spanned(
                generic_param,
                "Dispatch trait methods cannot contain non-lifetime generic parameters due to the lack of quantified constraints in Rust",
            ));
        }
    }

    receiver_record(method)?;

    Ok(())
}
