use proc_macro2::Span;
use syn::{Ident, Item, ItemImpl, ItemTrait};

use crate::functions::parse_getter_fields;
use crate::types::assoc_type_param::AssocTypeParam;
use crate::types::attributes::CgpComponentAttributes;
use crate::types::cgp_auto_getter::derive_blanket_impl;

/// The parsed `#[cgp_auto_getter]` input.
pub struct ItemCgpAutoGetter {
    /// The annotated trait.
    pub item_trait: ItemTrait,
}

impl ItemCgpAutoGetter {
    /// Parses the trait's attributes.
    pub fn preprocess(item_trait: &ItemTrait) -> syn::Result<Self> {
        let (_attributes, _records, item_trait) = CgpComponentAttributes::preprocess(item_trait)?;
        Ok(Self { item_trait })
    }

    /// Emits the trait and its blanket impl.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let item_trait = self.item_trait.clone().into();
        let item_impl = self.to_blanket_impl()?.into();

        Ok(vec![item_trait, item_impl])
    }

    /// Emits the blanket impl over `HasField`.
    pub fn to_blanket_impl(&self) -> syn::Result<ItemImpl> {
        let context_type = Ident::new("__Context__", Span::call_site());

        let fields = parse_getter_fields(&context_type, &self.item_trait)?;

        // The impl is on the context, so a `Self` in the trait's bounds stays right.
        let own_type = AssocTypeParam::from_trait(&self.item_trait)?;

        let blanket_impl =
            derive_blanket_impl(&context_type, &self.item_trait, &fields, own_type.as_ref())?;

        Ok(blanket_impl)
    }
}
