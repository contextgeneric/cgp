use syn::{Ident, ItemMod};

use crate::functions::{extract_and_parse_implicit_args, to_camel_case_str};
use crate::types::attributes::add_error_import;
use crate::types::cgp_module::{
    ModuleAttributes, ModuleItems, PreprocessedItemCgpModule, ReservedNames,
    reject_conflicting_implicit_fields, reject_implicit_method_generics, reject_item_attributes,
    reject_name_collisions, reject_public_lifetimes, reject_restricted_visibility,
};

/// The parsed `#[cgp_module]` input.
pub struct ItemCgpModule {
    /// The trait name from the attribute, if given.
    pub ident: Option<Ident>,
    /// The annotated module.
    pub item_mod: ItemMod,
}

impl ItemCgpModule {
    /// Sorts the module's items, parses its attributes, resolves the trait name, and rejects the
    /// input the design excludes.
    pub fn preprocess(&self) -> syn::Result<PreprocessedItemCgpModule> {
        let items = ModuleItems::sort(&self.item_mod)?;

        let mod_ident = self.item_mod.ident.clone();
        let ident = self.ident.clone().unwrap_or_else(|| {
            Ident::new(&to_camel_case_str(&mod_ident.to_string()), mod_ident.span())
        });

        let mut attributes = ModuleAttributes::parse(self.item_mod.attrs.clone())?;
        if attributes.function.handle_error.is_some() {
            add_error_import(&mut attributes.function.use_type)?;
        }

        reject_restricted_visibility(&items)?;
        reject_item_attributes(&items)?;
        reject_public_lifetimes(&items)?;

        let module_generics = attributes.generic_idents();
        reject_name_collisions(
            &items,
            &ReservedNames {
                trait_ident: &ident,
                use_type: &attributes.function.use_type,
                module_generics: &module_generics,
            },
        )?;

        let mut implicit_fields = Vec::new();
        for item_fn in &items.functions {
            reject_implicit_method_generics(item_fn)?;

            let mut inputs = item_fn.sig.inputs.clone();
            implicit_fields.extend(extract_and_parse_implicit_args(&mut inputs)?.fields);
        }
        reject_conflicting_implicit_fields(&implicit_fields)?;

        Ok(PreprocessedItemCgpModule {
            ident,
            mod_ident,
            vis: self.item_mod.vis.clone(),
            attributes,
            items,
        })
    }
}
