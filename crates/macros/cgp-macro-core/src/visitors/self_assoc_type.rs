use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::visit_mut::{VisitMut, visit_type_mut, visit_type_param_bound_mut};
use syn::{Ident, TraitItemType, Type, TypeParamBound, parse_quote};

/// Returns an associated type's bounds with `Self::Type` replaced by `Type`.
pub fn get_bounds_and_replace_self_assoc_type(
    item_type: &TraitItemType,
) -> Punctuated<TypeParamBound, Plus> {
    replace_self_assoc_type_in_bounds(item_type, &item_type.ident)
}

/// Returns an associated type's bounds with its own `Self::Type` replaced by `param_ident`.
pub fn replace_self_assoc_type_in_bounds(
    item_type: &TraitItemType,
    param_ident: &Ident,
) -> Punctuated<TypeParamBound, Plus> {
    let mut bounds = item_type.bounds.clone();
    let mut visitor = ReplaceSelfAssocTypeVisitor {
        type_ident: item_type.ident.clone(),
        param_ident: param_ident.clone(),
    };

    for bound in &mut bounds {
        visit_type_param_bound_mut(&mut visitor, bound);
    }

    bounds
}

/// Replaces `Self::Type` with a parameter in a bound.
pub struct ReplaceSelfAssocTypeVisitor {
    /// The associated type's name.
    pub type_ident: Ident,
    /// The parameter's name.
    pub param_ident: Ident,
}

impl VisitMut for ReplaceSelfAssocTypeVisitor {
    fn visit_type_mut(&mut self, node: &mut Type) {
        if let Type::Path(type_path) = node {
            let type_ident = &self.type_ident;
            if type_path == &parse_quote! { Self :: #type_ident } {
                let param_ident = &self.param_ident;
                *node = parse_quote!(#param_ident);
                return;
            }
        }

        visit_type_mut(self, node);
    }
}
