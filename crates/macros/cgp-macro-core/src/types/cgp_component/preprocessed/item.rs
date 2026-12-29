use syn::ItemTrait;

use crate::types::attributes::CgpComponentAttributes;
use crate::types::cgp_component::{CgpComponentArgs, EvaluatedCgpComponent};
use crate::types::dispatch::{DispatchRecords, to_component_dispatch_items};
use crate::types::empty_struct::EmptyStruct;

/// Pipeline stage after preprocessing: the plain trait plus the CGP modifier
/// attributes, carrying the methods that derive the provider trait, the blanket
/// impls, and the component marker.
pub struct PreprocessedCgpComponent {
    /// The component's arguments.
    pub args: CgpComponentArgs,
    /// The annotated trait.
    pub item_trait: ItemTrait,
    /// The trait's modifier attributes.
    pub attributes: CgpComponentAttributes,
    /// What each method of a `#[derive_dispatch]` component dispatches on, or `None` without the
    /// attribute.
    pub dispatch_records: Option<DispatchRecords>,
}

impl PreprocessedCgpComponent {
    /// Build the zero-sized `{Provider}Component` marker struct.
    /// Builds the component marker struct.
    pub fn to_component_struct(&self) -> EmptyStruct {
        let component_name = &self.args.component_name;
        let consumer_trait = &self.item_trait.ident;
        EmptyStruct {
            ident: component_name.ident.clone(),
            generics: component_name.type_generics.to_generics(),
            doc: Some(format!("Component marker for [`{consumer_trait}`].")),
            attributes: Vec::new(),
        }
    }

    /// Derive the marker struct, provider trait, and both blanket impls, yielding
    /// the final stage.
    /// Derives the component's items.
    pub fn eval(&self) -> syn::Result<EvaluatedCgpComponent> {
        let component_struct = self.to_component_struct();

        let (provider_trait, provider_impl) = self.to_provider_trait_and_blanket_impl()?;

        let consumer_impl = self.to_consumer_item_impl()?;

        let dispatch_items = self
            .dispatch_records
            .as_ref()
            .map(|records| {
                to_component_dispatch_items(&provider_trait, records, &self.args.context_ident)
            })
            .transpose()?;

        Ok(EvaluatedCgpComponent {
            component_struct,
            provider_trait,
            provider_impl,
            consumer_impl,
            consumer_trait: self.item_trait.clone(),
            attributes: self.attributes.clone(),
            args: self.args.clone(),
            dispatch_items,
        })
    }
}
