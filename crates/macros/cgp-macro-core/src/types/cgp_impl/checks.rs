use syn::visit::{self, Visit};
use syn::{Ident, ImplItem, TypePath};

use crate::types::implicits::ImplicitBound;

/// Rejects a source of an `#[implicit]` argument whose type names an associated type that the impl
/// block itself defines, as `request: Self::Request`. The impl's `where` clause would bound that
/// type, and so depend on the impl (`E0275`).
///
/// Postcondition: `Ok` exactly when no owner in `bounds` holds a path that starts with `Self::T`
/// for an associated type `T` that `impl_items` defines.
pub fn reject_own_associated_types(
    bounds: &[ImplicitBound],
    impl_items: &[ImplItem],
) -> syn::Result<()> {
    let own_types: Vec<&Ident> = impl_items
        .iter()
        .filter_map(|item| match item {
            ImplItem::Type(item) => Some(&item.ident),
            _ => None,
        })
        .collect();

    for bound in bounds {
        let mut finder = OwnTypeFinder {
            own_types: &own_types,
            found: None,
        };
        finder.visit_type(&bound.owner);

        if let Some((path, own_type)) = finder.found {
            let field_name = &bound.field.field_name;
            return Err(syn::Error::new_spanned(
                path,
                format!(
                    "the source of the implicit argument `{field_name}` has the type \
                     `Self::{own_type}`, which this impl defines, so the impl's `where` clause \
                     would depend on the impl; write the type that `{own_type}` is set to instead"
                ),
            ));
        }
    }

    Ok(())
}

struct OwnTypeFinder<'a> {
    own_types: &'a [&'a Ident],
    found: Option<(TypePath, Ident)>,
}

impl<'ast> Visit<'ast> for OwnTypeFinder<'_> {
    fn visit_type_path(&mut self, node: &'ast TypePath) {
        let mut segments = node.path.segments.iter().map(|segment| &segment.ident);

        if self.found.is_none()
            && node.qself.is_none()
            && segments.next().is_some_and(|first| first == "Self")
            && let Some(own_type) = segments.next()
            && self.own_types.contains(&own_type)
        {
            self.found = Some((node.clone(), own_type.clone()));
            return;
        }

        visit::visit_type_path(self, node);
    }
}
