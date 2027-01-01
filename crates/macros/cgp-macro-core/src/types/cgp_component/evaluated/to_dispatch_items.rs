use syn::{ImplItem, ImplItemFn, Item, ItemImpl, ItemTrait, Visibility};

use crate::exports::UseDispatch;
use crate::functions::parse_internal;
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::dispatch::DispatchEntry;
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// The hidden traits and impls that `#[derive_dispatch]` adds, one helper trait per
    /// associated type and one walk trait per method, or nothing for a component without the
    /// attribute. A walk trait is implemented on the enum's variant list, `Either` for a variant
    /// and `Void` for the end, and tries each variant in turn. The `UseDispatch` impl is a
    /// provider impl, so [`Self::to_use_dispatch_provider_impl`] emits it with the other provider
    /// impls. A component dispatches on an argument's type parameter or, when every method marks
    /// its receiver, on its context.
    pub fn to_dispatch_items(&self) -> Vec<Item> {
        self.dispatch_items
            .iter()
            .flat_map(|dispatch_items| dispatch_items.items.iter().cloned())
            .collect()
    }

    /// The `UseDispatch` provider impl of a `#[derive_dispatch]` component, or `None` without the
    /// attribute.
    pub fn to_use_dispatch_provider_impl(&self) -> syn::Result<Option<ItemProviderImpl>> {
        let Some(dispatch_items) = &self.dispatch_items else {
            return Ok(None);
        };

        Ok(Some(ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl: use_dispatch_impl(&self.provider_trait, dispatch_items.entry.clone())?,
        }))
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
