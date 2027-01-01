use cgp_macro_core::functions::strip_macro_prelude;
use prettyplease::unparse;
use proc_macro2::TokenStream;
use syn::{File, Ident, Item, Type, parse2};

/// Keeps the items of `file` that a snapshot view selects by the name prefixes `prefixes`.
///
/// Postcondition: the result holds exactly the items of `file` whose own name starts with one of
/// `prefixes`, and the impls whose trait's last path segment or self type's last path segment
/// starts with one of them, in `file`'s order, each unchanged. An item without a name of its own,
/// such as a `use`, is left out.
pub fn select_items(file: File, prefixes: &[String]) -> File {
    let selected = |ident: &Ident| {
        let name = ident.to_string();
        prefixes
            .iter()
            .any(|prefix| name.starts_with(prefix.as_str()))
    };

    let items = file
        .items
        .into_iter()
        .filter(|item| match item {
            Item::Impl(item_impl) => {
                let trait_selected = item_impl
                    .trait_
                    .as_ref()
                    .and_then(|(_, path, _)| path.segments.last())
                    .is_some_and(|segment| selected(&segment.ident));

                let self_selected = match &*item_impl.self_ty {
                    Type::Path(type_path) => type_path
                        .path
                        .segments
                        .last()
                        .is_some_and(|segment| selected(&segment.ident)),
                    _ => false,
                };

                trait_selected || self_selected
            }
            item => item_name(item).is_some_and(selected),
        })
        .collect();

    File { items, ..file }
}

/// The name an item declares, or `None` for an item without one, such as an impl or a `use`.
fn item_name(item: &Item) -> Option<&Ident> {
    match item {
        Item::Const(item) => Some(&item.ident),
        Item::Enum(item) => Some(&item.ident),
        Item::Fn(item) => Some(&item.sig.ident),
        Item::Macro(item) => item.ident.as_ref(),
        Item::Mod(item) => Some(&item.ident),
        Item::Static(item) => Some(&item.ident),
        Item::Struct(item) => Some(&item.ident),
        Item::Trait(item) => Some(&item.ident),
        Item::TraitAlias(item) => Some(&item.ident),
        Item::Type(item) => Some(&item.ident),
        Item::Union(item) => Some(&item.ident),
        _ => None,
    }
}

/// Formats the items of `body` that the view `prefixes` selects as Rust source for the snapshot.
pub fn pretty_format_view(body: TokenStream, prefixes: &[String]) -> syn::Result<String> {
    let parsed: File = parse2(strip_macro_prelude(body))?;
    Ok(unparse(&select_items(parsed, prefixes)))
}
