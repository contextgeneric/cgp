use proc_macro2::Span;
use syn::{Attribute, Ident, Item, ItemMod};

use crate::exports::IsTypeComponent;
use crate::functions::override_item_span;
use crate::names::{key_module_ident, private_key_module_ident};
use crate::parse_internal;
use crate::types::empty_struct::EmptyStruct;
use crate::types::ident::IdentWithTypeGenerics;

/// The items that `#[cgp_type]` writes in place of the key's struct:
///
/// - **A private module,** named after `consumer_trait`, as `__has_error_type`. It declares the key
///   itself, because a path through `super` does not reach a trait in a function's body, as in a
///   doctest.
/// - **The public module** inside it, named after `provider_trait`, as `error_type_provider`. It
///   holds the key's `short_name`, which is the name of the abstract type. Neither module is
///   `#[doc(hidden)]`, because an editor does not offer to import an item that another crate hides.
/// - **The re-export** of the key and of the public module beside the trait. Rust refuses an import
///   through a name that a macro wrote when a glob import brings in the same name. The path here
///   begins with the private module, which a glob of another module or crate does not bring in. The
///   short name is left out. Otherwise, a bare `Error` beside the trait would be the key, and would
///   hide a forgotten import of the abstract type.
/// - **The key's marker,** which a `type` statement needs.
///
/// `lint_levels` are those that the author sets on the trait and on its type. The private module
/// takes them, for both modules, because their names repeat the author's, such as a lowercase one
/// that the author allows.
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
    let private_module = private_key_module_ident(consumer_trait);
    let key_ident = &key.ident;
    let params = &key.type_generics;

    // rustdoc resolves each link where its item stands: those of the key and of the public module
    // in the private module, and that of the short name in the public one.
    let key_struct = EmptyStruct {
        ident: key_ident.clone(),
        generics: key.type_generics.to_generics(),
        doc: Some(format!(
            "Component marker for [`{consumer_trait}`](super::{consumer_trait})."
        )),
        attributes: Vec::new(),
    };
    let module_doc = format!(
        "The short name of the key of [`{consumer_trait}`](super::{consumer_trait}), for a `type` \
         statement."
    );
    let short_name_doc =
        format!("The short name of [`{key_ident}`](super::{key_ident}), for a `type` statement.");

    // The private module stands on the trait's name, so a clash with another item is reported
    // there. Its tokens still count as the macro's. Otherwise, a lint would report them at the
    // author's word.
    let mut key_module: ItemMod = override_item_span(
        Span::call_site().located_at(consumer_trait.span()),
        &parse_internal! {
            mod #private_module {
                #key_struct

                #[doc = #module_doc]
                pub mod #module {
                    #[doc = #short_name_doc]
                    pub type #short_name #params = super::#key_ident #params;
                }
            }
        },
    )?;
    key_module.attrs.extend(lint_levels);

    // The impl names the key by its short name, so that rustc counts the name as used. The name has
    // the macro's span here, since an editor would otherwise find this path at the author's word.
    let mut used_name = short_name.clone();
    used_name.set_span(Span::call_site());

    // Each name has a `pub use` of its own, since `unreachable_pub` reports a name in a braced list
    // at the author's word.
    Ok(vec![
        Item::Mod(key_module),
        parse_internal!(pub use #private_module::#key_ident;),
        parse_internal!(pub use #private_module::#module;),
        parse_internal!(impl #params #IsTypeComponent for #module::#used_name #params {}),
    ])
}
