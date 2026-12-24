use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::{Ident, Item, PathArguments, Type, TypePath, visit};

use crate::types::cgp_module::TypeMentions;
use crate::visitors::bare_alias_ident;

/// The names that the module type `item` mentions directly, in its struct's or enum's fields, its
/// alias's body, its generics, and its `where` clause.
///
/// A mention of a parameter is a bare alias reference, as `bare_alias_ident` defines it, whose
/// name is in `params`, which holds `Self` for the context beside the aliases and the module
/// generics. A mention of a module type is a single-segment, unqualified type path whose name is
/// in `module_types`, with or without generic arguments, so `Tagged<u8>` names `Tagged`. A path
/// of two or more segments, such as `self::Amount`, names neither.
///
/// Returns `None` when `item` is not a struct, an enum, or a type alias.
///
/// Postcondition: the result's `params` hold exactly the members of `params` that the item names as
/// bare paths, and its `module_types` exactly the members of `module_types` it names as
/// single-segment paths, in any type position of the item. A const module generic named in an
/// expression, as the `N` of `[u8; N]`, sits outside a type position, so it counts only where a
/// type path names it. The result still loses nothing: `capture_module_generics` gives every type
/// of a generic module every module generic, and `ModuleTypeNames` gives every type the module's
/// lifetimes.
pub fn collect_type_mentions(
    item: &Item,
    params: &BTreeSet<Ident>,
    module_types: &BTreeSet<Ident>,
) -> Option<TypeMentions> {
    let ident = match item {
        Item::Struct(item) => &item.ident,
        Item::Enum(item) => &item.ident,
        Item::Type(item) => &item.ident,
        _ => return None,
    };

    let mut collector = CollectMentions {
        params,
        module_types,
        mentions: TypeMentions {
            ident: ident.clone(),
            params: BTreeSet::new(),
            module_types: BTreeSet::new(),
        },
    };

    collector.visit_item(item);

    Some(collector.mentions)
}

struct CollectMentions<'a> {
    params: &'a BTreeSet<Ident>,
    module_types: &'a BTreeSet<Ident>,
    mentions: TypeMentions,
}

impl<'ast> Visit<'ast> for CollectMentions<'_> {
    fn visit_type(&mut self, ty: &'ast Type) {
        if let Some(ident) = bare_alias_ident(ty)
            && self.params.contains(ident)
        {
            self.mentions.params.insert(ident.clone());
            return;
        }

        if let Some(ident) = single_segment_ident(ty)
            && self.module_types.contains(ident)
        {
            self.mentions.module_types.insert(ident.clone());
        }

        // A module type's generic arguments, such as `Tagged<Currency>`, may name more.
        visit::visit_type(self, ty);
    }
}

/// The name of an unqualified, single-segment type path, whatever its generic arguments.
fn single_segment_ident(ty: &Type) -> Option<&Ident> {
    if let Type::Path(TypePath { qself: None, path }) = ty
        && path.leading_colon.is_none()
        && path.segments.len() == 1
        && !matches!(path.segments[0].arguments, PathArguments::Parenthesized(_))
    {
        return Some(&path.segments[0].ident);
    }

    None
}
