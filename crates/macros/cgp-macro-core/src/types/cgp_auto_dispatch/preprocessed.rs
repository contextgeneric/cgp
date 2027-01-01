use syn::ItemTrait;

use crate::types::cgp_auto_dispatch::{EvaluatedCgpAutoDispatch, to_plain_trait_dispatch};

/// The checked `#[cgp_auto_dispatch]` input: a trait whose every item is a method or an
/// associated type that the macro can dispatch.
pub struct PreprocessedCgpAutoDispatch {
    /// The annotated trait.
    pub item_trait: ItemTrait,
}

impl PreprocessedCgpAutoDispatch {
    /// Evaluates the trait into its walks and the blanket impl that starts them.
    ///
    /// Errors: those of [`to_plain_trait_dispatch`].
    pub fn eval(&self) -> syn::Result<EvaluatedCgpAutoDispatch> {
        let (dispatch_items, blanket_impl) = to_plain_trait_dispatch(&self.item_trait)?;

        Ok(EvaluatedCgpAutoDispatch {
            item_trait: self.item_trait.clone(),
            dispatch_items,
            blanket_impl,
        })
    }
}
