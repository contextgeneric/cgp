use proc_macro2::Span;
use syn::{Ident, Item, ItemMod, parse_quote};

use crate::exports::IsTypeComponent;
use crate::functions::override_item_span;
use crate::names::key_module_ident;
use crate::parse_internal;
use crate::types::empty_struct::EmptyStruct;
use crate::types::ident::IdentWithTypeGenerics;

/// The items that `#[cgp_type]` writes in place of the key's struct: the inner module, named after
/// `provider_trait`, which holds the key and its `short_name`, the re-export of the key beside the
/// trait, and the key's marker. The `short_name` is the name of the abstract type, for a `type`
/// statement.
///
/// The module declares the key itself, since a path through `super` does not reach a trait that
/// stands in a function's body, as in a doctest. It is not `#[doc(hidden)]`, since an editor does
/// not offer to import an item that another crate hides. The re-export leaves the short name out,
/// since a bare `Error` beside the trait would then be the key where the author forgot to import
/// the abstract type.
///
/// Errors: a `provider_trait` that gives no module name.
pub fn type_key_items(
    provider_trait: &Ident,
    consumer_trait: &Ident,
    short_name: &Ident,
    key: &IdentWithTypeGenerics,
) -> syn::Result<Vec<Item>> {
    let module = key_module_ident(provider_trait)?;
    let key_ident = &key.ident;
    let params = &key.type_generics;

    // rustdoc resolves the key's link inside the module, and the module's own beside the trait.
    let key_struct = EmptyStruct {
        ident: key_ident.clone(),
        generics: key.type_generics.to_generics(),
        doc: Some(format!(
            "Component marker for [`{consumer_trait}`](super::{consumer_trait})."
        )),
        attributes: Vec::new(),
    };
    let short_name_doc = format!("The short name of [`{key_ident}`], for a `type` statement.");

    // The module stands on the provider's name, so a clash with another item is reported there. Its
    // tokens still count as the macro's, or `unreachable_pub` would blame the author's word for the
    // module's `pub`.
    let mut key_module: ItemMod = override_item_span(
        Span::call_site().located_at(provider_trait.span()),
        &parse_internal! {
            pub mod #module {
                #key_struct

                #[doc = #short_name_doc]
                pub type #short_name #params = #key_ident #params;
            }
        },
    )?;
    let module_doc =
        format!("The key of [`{consumer_trait}`], and its short name for a `type` statement.");
    key_module.attrs.push(parse_quote!(#[doc = #module_doc]));

    // The impl names the key by its short name, so that rustc counts the name as used. Its span is
    // the macro's, since an editor would otherwise find this path at the author's word.
    let mut used_name = short_name.clone();
    used_name.set_span(Span::call_site());

    Ok(vec![
        Item::Mod(key_module),
        parse_internal!(pub use #module::#key_ident;),
        parse_internal!(impl #params #IsTypeComponent for #module::#used_name #params {}),
    ])
}
