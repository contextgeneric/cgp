use syn::{Ident, Item, ItemMod, parse_quote};

use crate::functions::override_item_span;
use crate::names::key_module_ident;
use crate::parse_internal;
use crate::types::empty_struct::EmptyStruct;
use crate::types::ident::IdentWithTypeGenerics;

/// The items that `#[cgp_type]` writes in place of the key's struct: the inner module, named after
/// `provider_trait`, which declares the key, and the re-export of the key beside the trait.
///
/// The module declares the key itself, since a path through `super` does not reach a trait that
/// stands in a function's body, as in a doctest. It is not `#[doc(hidden)]`, since an editor does
/// not offer to import an item that another crate hides.
///
/// Errors: a `provider_trait` that gives no module name.
pub fn type_key_items(
    provider_trait: &Ident,
    consumer_trait: &Ident,
    key: &IdentWithTypeGenerics,
) -> syn::Result<Vec<Item>> {
    let module = key_module_ident(provider_trait)?;
    let key_ident = &key.ident;

    // rustdoc resolves the key's link inside the module, and the module's own beside the trait.
    let key_struct = EmptyStruct {
        ident: key_ident.clone(),
        generics: key.type_generics.to_generics(),
        doc: Some(format!(
            "Component marker for [`{consumer_trait}`](super::{consumer_trait})."
        )),
        attributes: Vec::new(),
    };
    // The module stands on the provider's name, so a clash with another item is reported there.
    let mut key_module: ItemMod = override_item_span(
        provider_trait.span(),
        &parse_internal! {
            pub mod #module {
                #key_struct
            }
        },
    )?;
    let module_doc = format!("The key of [`{consumer_trait}`].");
    key_module.attrs.push(parse_quote!(#[doc = #module_doc]));

    Ok(vec![
        Item::Mod(key_module),
        parse_internal!(pub use #module::#key_ident;),
    ])
}
