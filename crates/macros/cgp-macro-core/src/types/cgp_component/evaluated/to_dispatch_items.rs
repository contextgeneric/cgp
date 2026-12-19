use syn::Item;

use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::dispatch::{
    DispatchItems, DispatchTarget, to_argument_dispatch_items, to_receiver_dispatch_items,
};
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// The hidden traits and impls that `#[derive_dispatch]` adds, one helper trait per
    /// associated type and one walk trait per method, or nothing for a component without the
    /// attribute. A walk trait is implemented on the enum's variant list, `Either` for a variant
    /// and `Void` for the end, and tries each variant in turn. The `UseDispatch` impl is a
    /// provider impl, so [`Self::to_use_dispatch_provider_impl`] emits it with the other provider
    /// impls. A component dispatches on an argument's type parameter or, when every method marks
    /// its receiver, on its context.
    pub fn to_dispatch_items(&self) -> syn::Result<Vec<Item>> {
        match self.dispatch_parts()? {
            Some(parts) => Ok(parts.items),
            None => Ok(Vec::new()),
        }
    }

    /// The `UseDispatch` provider impl of a `#[derive_dispatch]` component, or `None` without the
    /// attribute.
    pub fn to_use_dispatch_provider_impl(&self) -> syn::Result<Option<ItemProviderImpl>> {
        Ok(self.dispatch_parts()?.map(|parts| ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl: parts.use_dispatch_impl,
        }))
    }

    fn dispatch_parts(&self) -> syn::Result<Option<DispatchItems>> {
        let Some(derive_dispatch) = &self.attributes.derive_dispatch else {
            return Ok(None);
        };

        let records = &derive_dispatch.records;

        match &records.target {
            DispatchTarget::TypeParam(_) => {
                to_argument_dispatch_items(&self.provider_trait, &self.consumer_trait, records)
                    .map(Some)
            }
            DispatchTarget::Receiver => to_receiver_dispatch_items(
                &self.provider_trait,
                &self.consumer_trait,
                records,
                &self.args.context_ident,
            )
            .map(Some),
        }
    }
}
