use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, Type, WherePredicate};

use crate::parse_internal;
use crate::types::attributes::UseTypeAttributes;

/// The bounds that make every step output of a composite share the context's imported abstract
/// types, so `?` converts each step's error into the composite's.
///
/// Postcondition: for each name in `outputs`, and for each `#[use_type]` import on `Self`, one
/// predicate `Name: Trait<Assoc = <Self as Trait>::Assoc, ...>` binds every type the import names
/// without arguments of its own. An import `in` another context, and a type with its own
/// arguments, stay out of the bindings, and an import without bindings adds nothing. A composite
/// without imports gets an empty list.
pub fn shared_type_predicates(
    outputs: &[Ident],
    use_type: &UseTypeAttributes,
) -> syn::Result<Vec<WherePredicate>> {
    if use_type.attributes.is_empty() {
        return Ok(Vec::new());
    }

    let self_type: Type = parse_internal!(Self);
    let specs = use_type.resolved_specs_for(&self_type)?;
    let mut predicates = Vec::new();

    for spec in specs.iter().filter(|spec| spec.context_type == self_type) {
        let trait_path = &spec.trait_path;

        let bindings: Vec<TokenStream> = spec
            .type_idents
            .iter()
            .filter(|type_ident| type_ident.args.is_none())
            .map(|type_ident| {
                let assoc = &type_ident.type_ident;
                quote!(#assoc = <Self as #trait_path>::#assoc)
            })
            .collect();

        if bindings.is_empty() {
            continue;
        }

        let bound = trait_path.to_bound_tokens(&bindings);

        for output in outputs {
            predicates.push(parse_internal!(#output: #bound));
        }
    }

    Ok(predicates)
}
