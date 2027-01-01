use syn::Type;

use crate::parse_internal;
use crate::types::attributes::{UseTypeAttributes, use_error_type_attribute};

/// Imports `HasErrorType.Error` for `#[handle_error]`, unless the item already imports it or
/// already names another import `Error`.
///
/// Postcondition: adds the import `HasErrorType.Error` exactly when no spec imports `Error` from a
/// trait named `HasErrorType` for `Self`, under any alias, and no spec uses the alias `Error`;
/// nothing else in `use_type` changes. A spec with `in Context` imports another context's error,
/// which does not count as the item's own.
pub fn add_error_import(use_type: &mut UseTypeAttributes) -> syn::Result<()> {
    let self_type: Type = parse_internal! { Self };

    let imported = use_type.attributes.iter().any(|spec| {
        let from_error_trait =
            spec.trait_path.ident() == "HasErrorType" && spec.context_type == self_type;
        spec.type_idents.iter().any(|ident| {
            (from_error_trait && ident.type_ident == "Error") || ident.alias_ident() == "Error"
        })
    });

    if !imported {
        use_type.attributes.push(use_error_type_attribute()?);
    }

    Ok(())
}
