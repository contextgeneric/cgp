use proc_macro2::Span;
use syn::{Attribute, Ident, Item, ItemMod, parse_quote};

use crate::exports::IsTypeComponent;
use crate::functions::override_item_span;
use crate::names::key_module_ident;
use crate::parse_internal;
use crate::types::empty_struct::EmptyStruct;
use crate::types::ident::IdentWithTypeGenerics;

/// The items that `#[cgp_type]` writes in place of the key's struct:
///
/// - **The inner module,** named after `provider_trait`. It holds the key and its `short_name`,
///   which is the name of the abstract type. The module declares the key itself, because a path
///   through `super` does not reach a trait in a function's body, as in a doctest. It is not
///   `#[doc(hidden)]`, because an editor does not offer to import an item that another crate hides.
/// - **The re-export of the key** beside the trait. It leaves the short name out. Otherwise, a bare
///   `Error` beside the trait would be the key, and would hide a forgotten import of the abstract
///   type.
/// - **The key's marker,** which a `type` statement needs.
///
/// `lint_levels` are those that the author sets on the trait and on its type. The module takes them
/// because its names repeat the author's, such as a lowercase one that the author allows.
///
/// Errors: a `provider_trait` that gives no module name.
pub fn type_key_items(
    provider_trait: &Ident,
    consumer_trait: &Ident,
    short_name: &Ident,
    key: &IdentWithTypeGenerics,
    lint_levels: Vec<Attribute>,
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
    // tokens still count as the macro's. Otherwise, `unreachable_pub` would report the module's
    // `pub` at the author's word.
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
    key_module.attrs.extend(lint_levels);

    // The impl names the key by its short name, so that rustc counts the name as used. The name has
    // the macro's span here, since an editor would otherwise find this path at the author's word.
    let mut used_name = short_name.clone();
    used_name.set_span(Span::call_site());

    Ok(vec![
        Item::Mod(key_module),
        parse_internal!(pub use #module::#key_ident;),
        parse_internal!(impl #params #IsTypeComponent for #module::#used_name #params {}),
    ])
}
