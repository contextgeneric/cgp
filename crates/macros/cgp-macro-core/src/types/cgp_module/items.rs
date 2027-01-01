use syn::{Item, ItemFn, ItemMod, ItemUse};

use crate::types::cgp_module::ModuleTypeItem;

/// The items of a `#[cgp_module]` module, sorted by kind.
pub struct ModuleItems {
    /// The `use` declarations, kept as written.
    pub uses: Vec<ItemUse>,
    /// The structs, enums, and type aliases.
    pub types: Vec<ModuleTypeItem>,
    /// The functions, which become the traits' methods.
    pub functions: Vec<ItemFn>,
}

impl ModuleItems {
    /// Sorts the items of `item_mod`, rejecting a module without an inline body and every item
    /// kind other than structs, enums, type aliases, functions, and `use` declarations.
    pub fn sort(item_mod: &ItemMod) -> syn::Result<Self> {
        let Some((_, items)) = &item_mod.content else {
            return Err(syn::Error::new_spanned(
                item_mod,
                "`#[cgp_module]` needs an inline module body, as in `mod transfers { ... }`",
            ));
        };

        let mut sorted = Self {
            uses: Vec::new(),
            types: Vec::new(),
            functions: Vec::new(),
        };

        for item in items {
            if let Some(module_type) = ModuleTypeItem::from_item(item) {
                sorted.types.push(module_type);
                continue;
            }

            match item {
                Item::Use(item) => sorted.uses.push(item.clone()),
                Item::Fn(item) => sorted.functions.push(item.clone()),
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        "`#[cgp_module]` accepts only structs, enums, type aliases, functions, and \
                         `use` declarations; move this item out of the module",
                    ));
                }
            }
        }

        Ok(sorted)
    }
}
