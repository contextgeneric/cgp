use syn::{ItemTrait, Path};

use crate::functions::parse_internal;

/// The path `Trait<Params..>` that names `item_trait` with its own generic parameters.
pub fn trait_path(item_trait: &ItemTrait) -> syn::Result<Path> {
    let ident = &item_trait.ident;
    let type_generics = item_trait.generics.split_for_impl().1;
    Ok(parse_internal!(#ident #type_generics))
}
