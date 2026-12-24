use quote::format_ident;
use syn::Ident;

/// The name of the walk trait of the method `method`, for the hidden traits named after `prefix`:
/// `__CgpDispatchWalk__{prefix}__{method}`. Every walk's name starts with `__CgpDispatchWalk__`.
pub fn walk_trait_ident(prefix: &Ident, method: &Ident) -> Ident {
    format_ident!("__CgpDispatchWalk__{}__{}", prefix, method)
}

/// The name of the helper trait that reads the associated type `assoc_type` from a variant, for
/// the hidden traits named after `prefix`: `__CgpDispatchType__{prefix}__{assoc_type}`.
pub fn assoc_helper_ident(prefix: &Ident, assoc_type: &Ident) -> Ident {
    format_ident!("__CgpDispatchType__{}__{}", prefix, assoc_type)
}
