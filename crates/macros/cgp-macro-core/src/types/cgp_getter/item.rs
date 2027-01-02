use syn::{Error, Item};

use crate::functions::parse_getter_fields;
use crate::types::assoc_type_param::AssocTypeParam;
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::cgp_getter::GetterField;
use crate::types::provider_impl::ItemProviderImpls;

/// The evaluated `#[cgp_getter]` component.
pub struct ItemCgpGetter {
    /// The component's items.
    pub item_component: EvaluatedCgpComponent,
    /// The getter's fields.
    pub fields: Vec<GetterField>,
    /// The parameter for the getter's own associated type, when the trait declares one.
    pub own_type: Option<AssocTypeParam>,
}

impl ItemCgpGetter {
    /// Emits the component's items.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        if self.item_component.attributes.derive_dyn.is_some() {
            return Err(Error::new_spanned(
                &self.item_component.consumer_trait.ident,
                "`#[derive_dyn]` does not apply to a `#[cgp_getter]` trait, whose getters read the \
                 context's fields, so a dyn value would have nothing to choose",
            ));
        }

        if self.item_component.attributes.derive_dispatch.is_some() {
            return Err(Error::new_spanned(
                &self.item_component.consumer_trait.ident,
                "`#[derive_dispatch]` does not apply to a `#[cgp_getter]` trait, whose getters read \
                 the context's fields rather than a variant's payload",
            ));
        }

        if self.item_component.attributes.derive_dyn_dispatch.is_some() {
            return Err(Error::new_spanned(
                &self.item_component.consumer_trait.ident,
                "`#[derive_dyn_dispatch]` does not apply to a `#[cgp_getter]` trait, whose getters \
                 read the context's fields rather than a value behind a pointer",
            ));
        }

        let mut items = self.item_component.to_items()?;

        let item_impls = self.to_item_provider_impls()?.to_item_impls()?;
        items.extend(item_impls.into_iter().map(Item::Impl));

        Ok(items)
    }

    /// Emits the `UseFields`, `UseField`, and `WithProvider` impls.
    pub fn to_item_provider_impls(&self) -> syn::Result<ItemProviderImpls> {
        let mut items = ItemProviderImpls::default();

        items.items.push(self.to_use_fields_impl()?);
        items.items.extend(self.to_use_field_impl()?);
        items.items.extend(self.to_with_provider_impl()?);

        Ok(items)
    }
}

impl TryFrom<EvaluatedCgpComponent> for ItemCgpGetter {
    type Error = Error;

    fn try_from(item_component: EvaluatedCgpComponent) -> Result<Self, Self::Error> {
        let fields = parse_getter_fields(
            &item_component.args.context_ident,
            &item_component.consumer_trait,
        )?;

        // The impls are on providers, so the bounds come from the provider trait, where a `Self`
        // for the context is the context already.
        let own_type = AssocTypeParam::from_trait(&item_component.provider_trait)?;

        Ok(Self {
            item_component,
            fields,
            own_type,
        })
    }
}
