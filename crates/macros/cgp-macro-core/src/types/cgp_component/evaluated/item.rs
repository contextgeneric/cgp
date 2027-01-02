use syn::{Item, ItemImpl, ItemTrait};

use crate::functions::push_doc_line;
use crate::types::attributes::{
    CgpComponentAttributes, check_dyn_component, check_dyn_dispatch_component,
};
use crate::types::cgp_component::CgpComponentArgs;
use crate::types::dispatch::{DispatchItems, DynDispatchSpec};
use crate::types::empty_struct::EmptyStruct;
use crate::types::provider_impl::{ItemProviderImpl, ItemProviderImpls};

/// Final pipeline stage: the derived items, plus the args and attributes from
/// which the other items are built. These are the provider impls and the items of
/// `#[derive_delegate]`, `#[derive_dyn]`, `#[derive_dispatch]`, `#[derive_dyn_dispatch]`, and
/// `#[prefix]`.
pub struct EvaluatedCgpComponent {
    /// The component marker struct.
    pub component_struct: EmptyStruct,
    /// The consumer trait.
    pub consumer_trait: ItemTrait,
    /// The consumer trait's blanket impl.
    pub consumer_impl: ItemImpl,
    /// The provider trait.
    pub provider_trait: ItemTrait,
    /// The provider trait's blanket impl.
    pub provider_impl: ItemImpl,
    /// The component's arguments.
    pub args: CgpComponentArgs,
    /// The component's attributes.
    pub attributes: CgpComponentAttributes,
    /// The walks of a `#[derive_dispatch]` component, or `None` without the attribute.
    pub dispatch_items: Option<DispatchItems>,
    /// Which argument of each method of a `#[derive_dyn_dispatch]` component can be a trait
    /// object, or `None` without the attribute.
    pub dyn_dispatch: Option<DynDispatchSpec>,
}

impl EvaluatedCgpComponent {
    /// Emits the five core items in fixed order (consumer trait, consumer impl,
    /// provider trait, provider impl, marker struct), then `#[derive_dyn]`'s
    /// dyn-compatible trait and its `AsDyn` impl, then those of
    /// `#[derive_dyn_dispatch]` with its blanket impl, then the walks of
    /// `#[derive_dispatch]`, and last the provider impls.
    ///
    /// A component with a dyn-compatible trait is checked first, so a trait that
    /// the dyn-compatible one cannot carry is rejected before anything is emitted.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let key_struct = Item::Struct(self.component_struct.to_item_struct());

        self.to_items_with_key(vec![key_struct])
    }

    /// The items of [`to_items`](Self::to_items), with `key_items` in place of the marker
    /// struct.
    ///
    /// Precondition: `key_items` bring the key into scope beside the trait, under its name.
    pub fn to_items_with_key(&self, key_items: Vec<Item>) -> syn::Result<Vec<Item>> {
        if self.attributes.derive_dyn.is_some() {
            check_dyn_component(&self.consumer_trait)?;
        }

        if self.attributes.derive_dyn_dispatch.is_some() {
            check_dyn_dispatch_component(&self.consumer_trait)?;
        }

        let mut items = vec![
            Item::Trait(self.consumer_trait.clone()),
            Item::Impl(self.consumer_impl.clone()),
            Item::Trait(self.to_documented_provider_trait()),
            Item::Impl(self.provider_impl.clone()),
        ];

        items.extend(key_items);
        items.extend(self.to_dyn_items()?);
        items.extend(self.to_dyn_dispatch_items()?);
        items.extend(self.to_dispatch_items());

        let item_impls = self.to_item_impls()?.into_iter().map(Item::Impl);

        items.extend(item_impls);

        Ok(items)
    }

    /// The provider trait with a doc line naming its component key, so a reader
    /// who hovers the trait in a `use` line learns which key to import beside it.
    /// The line follows the consumer trait's copied doc as its own paragraph. It
    /// is added here rather than to `provider_trait`, whose attributes the
    /// generated impls copy.
    pub fn to_documented_provider_trait(&self) -> ItemTrait {
        let mut provider_trait = self.provider_trait.clone();

        let consumer_ident = &self.consumer_trait.ident;
        let component_ident = &self.args.component_name.ident;
        let key_doc = format!(
            "Provider trait for [`{consumer_ident}`]. A provider imports this trait's \
             component key, [`{component_ident}`], beside it."
        );

        push_doc_line(&mut provider_trait.attrs, &key_doc);

        provider_trait
    }

    /// The provider impls of `to_provider_impls`, each with its `IsProviderFor`
    /// impl, followed by one namespace impl per `#[prefix]`.
    pub fn to_item_impls(&self) -> syn::Result<Vec<ItemImpl>> {
        let mut item_impls = self.to_provider_impls()?.to_item_impls()?;

        item_impls.extend(self.to_prefix_impls()?);

        Ok(item_impls)
    }

    /// The `UseContext` and `RedirectLookup` impls, which every component has, and
    /// those that its attributes ask for: one per `#[derive_delegate]` wrapper,
    /// `UseDyn` for `#[derive_dyn]`, `UseDispatch` for `#[derive_dispatch]`, and
    /// `UseDynDispatch` for `#[derive_dyn_dispatch]`.
    pub fn to_provider_impls(&self) -> syn::Result<ItemProviderImpls> {
        let mut provider_impls = ItemProviderImpls::default();

        let use_context_impl = self.to_use_context_impl()?;
        provider_impls.items.push(use_context_impl);

        let redirect_lookup_impl = self.to_redirect_lookup_impl()?;
        provider_impls.items.push(redirect_lookup_impl);

        let use_delegate_impls = self.to_use_delegate_impls()?;
        provider_impls.items.extend(use_delegate_impls.items);

        provider_impls
            .items
            .extend(self.to_use_dyn_provider_impl()?);

        provider_impls
            .items
            .extend(self.to_use_dispatch_provider_impl()?);

        provider_impls
            .items
            .extend(self.to_use_dyn_dispatch_provider_impl()?);

        Ok(provider_impls)
    }

    /// Builds one dispatching provider impl per wrapper that a `#[derive_delegate]`
    /// names, such as `UseDelegate`.
    pub fn to_use_delegate_impls(&self) -> syn::Result<ItemProviderImpls> {
        let provider_trait = &self.provider_trait;
        let component_type = self.args.component_name.to_type();
        let mut provider_impls = ItemProviderImpls::default();

        for delegate_attribute in &self.attributes.derive_delegate_attributes.attributes {
            let item_impl = delegate_attribute.to_provider_impl(provider_trait)?;
            provider_impls.items.push(ItemProviderImpl {
                component_type: component_type.clone(),
                item_impl,
            })
        }

        Ok(provider_impls)
    }

    /// Builds one namespace impl per `#[prefix]` attribute.
    pub fn to_prefix_impls(&self) -> syn::Result<Vec<ItemImpl>> {
        let component_name = &self.args.component_name;
        let mut provider_impls = Vec::new();

        for attribute in &self.attributes.prefixes {
            let provider_impl = attribute.to_namespace_impl(component_name)?;
            provider_impls.push(provider_impl)
        }

        Ok(provider_impls)
    }
}
