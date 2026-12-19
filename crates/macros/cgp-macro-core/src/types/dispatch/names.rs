use quote::format_ident;
use syn::Ident;

/// The name of the walk trait of the method `method`, for the hidden traits named after `prefix`.
pub fn walk_trait_ident(prefix: &Ident, method: &Ident) -> Ident {
    format_ident!("__{}__method__{}", prefix, method)
}

/// The name of the helper trait that reads the associated type `assoc_type` from a variant, for
/// the hidden traits named after `prefix`.
pub fn assoc_helper_ident(prefix: &Ident, assoc_type: &Ident) -> Ident {
    format_ident!("__{}__type__{}", prefix, assoc_type)
}
