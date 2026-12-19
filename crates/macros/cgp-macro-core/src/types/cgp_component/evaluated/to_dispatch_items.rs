use syn::{ImplItem, ImplItemFn, Item, ItemImpl, ItemTrait, Visibility};

use crate::exports::UseDispatch;
use crate::functions::parse_internal;
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::dispatch::{
    DispatchEntry, DispatchItems, DispatchTarget, to_argument_dispatch_items,
    to_receiver_dispatch_items,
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
        let Some(parts) = self.dispatch_parts()? else {
            return Ok(None);
        };

        Ok(Some(ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl: use_dispatch_impl(&self.provider_trait, parts.entry)?,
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

/// The `UseDispatch<__Inner__>` impl of `provider_trait` around the walk's entry, with the
/// provider trait's attributes and safety and the entry's methods in the provider form.
fn use_dispatch_impl(provider_trait: &ItemTrait, entry: DispatchEntry) -> syn::Result<ItemImpl> {
    let provider_ident = &provider_trait.ident;
    let (_, type_generics, _) = provider_trait.generics.split_for_impl();

    let mut items: Vec<ImplItem> = entry.assoc_items.into_iter().map(ImplItem::Type).collect();

    items.extend(entry.methods.into_iter().map(|method| {
        ImplItem::Fn(ImplItemFn {
            attrs: Vec::new(),
            vis: Visibility::Inherited,
            defaultness: None,
            sig: method.signature,
            block: method.body,
        })
    }));

    Ok(ItemImpl {
        attrs: provider_trait.attrs.clone(),
        defaultness: None,
        unsafety: provider_trait.unsafety,
        impl_token: Default::default(),
        generics: entry.generics,
        trait_: Some((
            None,
            parse_internal!(#provider_ident #type_generics),
            Default::default(),
        )),
        self_ty: Box::new(parse_internal!(#UseDispatch<__Inner__>)),
        brace_token: Default::default(),
        items,
    })
}
