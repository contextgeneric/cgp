use syn::parse::{Parse, ParseStream};
use syn::{Ident, Item, ItemImpl, ItemStruct};

use crate::types::cgp_data::{
    derive_builder_struct, derive_delegate_impls, derive_finalize_build_impl,
    derive_has_builder_impl, derive_has_field_impls, derive_has_field_impls_from_struct,
    derive_has_fields_impls_from_struct, derive_into_builder_impl,
    derive_partial_data_impl_from_struct, derive_update_field_impls,
};

/// The parsed `#[derive(CgpRecord)]` input.
pub struct ItemCgpRecord {
    /// The annotated struct.
    pub item_struct: ItemStruct,
}

impl ItemCgpRecord {
    /// Emits the record's items.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let has_field_impls = self.to_has_field_impls()?;
        let has_fields_impls = self.to_has_fields_impls()?;
        let build_field_impls = self.to_build_field_items()?;
        let delegate_impls = self.to_delegate_impls()?;

        let mut items = Vec::new();

        items.extend(has_field_impls.into_iter().map(Item::from));
        items.extend(has_fields_impls.into_iter().map(Item::from));
        items.extend(build_field_impls);
        items.extend(delegate_impls.into_iter().map(Item::from));

        Ok(items)
    }

    /// Emits the impls that forward the record's wiring to its partial record, which
    /// `#[derive(BuildField)]` alone leaves out.
    pub fn to_delegate_impls(&self) -> syn::Result<Vec<ItemImpl>> {
        derive_delegate_impls(&self.item_struct, &self.builder_ident())
    }

    /// The name of the record's partial record, `__Partial{Name}`.
    pub fn builder_ident(&self) -> Ident {
        let context_ident = &self.item_struct.ident;
        Ident::new(&format!("__Partial{context_ident}"), context_ident.span())
    }

    /// Emits the `HasField` impls.
    pub fn to_has_field_impls(&self) -> syn::Result<Vec<ItemImpl>> {
        derive_has_field_impls_from_struct(&self.item_struct)
    }

    /// Emits the `HasFields` impls.
    pub fn to_has_fields_impls(&self) -> syn::Result<Vec<ItemImpl>> {
        derive_has_fields_impls_from_struct(&self.item_struct)
    }

    /// Emits the builder and its impls.
    pub fn to_build_field_items(&self) -> syn::Result<Vec<Item>> {
        let item_struct = &self.item_struct;

        let builder_ident = self.builder_ident();

        let builder_struct = derive_builder_struct(item_struct, &builder_ident)?;

        let has_builder_impl = derive_has_builder_impl(item_struct, &builder_ident)?;

        let into_builder_impl = derive_into_builder_impl(item_struct, &builder_ident)?;

        let partial_data_impl = derive_partial_data_impl_from_struct(item_struct, &builder_ident)?;

        let finalize_build_impl = derive_finalize_build_impl(item_struct, &builder_ident)?;

        let update_field_impls = derive_update_field_impls(item_struct, &builder_ident)?;

        let has_field_impls = derive_has_field_impls(item_struct, &builder_ident)?;

        let mut items = vec![
            builder_struct.into(),
            has_builder_impl.into(),
            into_builder_impl.into(),
            partial_data_impl.into(),
            finalize_build_impl.into(),
        ];

        items.extend(update_field_impls.into_iter().map(Item::from));
        items.extend(has_field_impls.into_iter().map(Item::from));

        Ok(items)
    }
}

impl Parse for ItemCgpRecord {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let item_struct = input.parse()?;

        Ok(Self { item_struct })
    }
}
