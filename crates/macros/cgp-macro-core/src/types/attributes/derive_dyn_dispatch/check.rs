use syn::{ItemTrait, TraitItem};

use crate::types::attributes::{check_dyn_assoc_item, check_dyn_signature};
use crate::types::dispatch::DispatchMacro;

/// Rejects a component whose methods or associated types the dyn-compatible trait of
/// `#[derive_dyn_dispatch]` cannot have, before anything is generated.
///
/// Precondition: each method of `consumer_trait` keeps the generics, and the argument and return
/// types the user wrote, as for
/// [`check_dyn_component`](crate::types::attributes::check_dyn_component).
///
/// Postcondition: `Ok` exactly when every method passes [`check_dyn_signature`] and every other
/// item [`check_dyn_assoc_item`].
pub fn check_dyn_dispatch_component(consumer_trait: &ItemTrait) -> syn::Result<()> {
    let attribute = DispatchMacro::DeriveDynDispatch.attribute();

    for item in &consumer_trait.items {
        match item {
            TraitItem::Fn(method) => check_dyn_signature(&method.sig, attribute)?,
            item => check_dyn_assoc_item(item, attribute)?,
        }
    }

    Ok(())
}
