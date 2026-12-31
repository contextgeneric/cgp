use syn::visit_mut::{VisitMut, visit_type_mut};
use syn::{Ident, PathArguments, Type, TypePath};

use crate::names::assoc_type_param_ident;

/// Writes the parameter of an associated type in place of its `Self::` path, for the types that the
/// block declares: `__ErrorType__` for `Self::Error`.
pub struct AssocTypeParamsVisitor<'a> {
    /// The associated types that have a parameter.
    pub assoc_idents: &'a [Ident],
}

impl VisitMut for AssocTypeParamsVisitor<'_> {
    fn visit_type_mut(&mut self, node: &mut Type) {
        if let Type::Path(TypePath { qself: None, path }) = node
            && path.leading_colon.is_none()
            && path.segments.len() >= 2
            && path.segments[0].ident == "Self"
            && matches!(path.segments[0].arguments, PathArguments::None)
            && self.assoc_idents.contains(&path.segments[1].ident)
        {
            let segments = std::mem::take(&mut path.segments);
            path.segments = segments.into_iter().skip(1).collect();
            path.segments[0].ident = assoc_type_param_ident(&path.segments[0].ident);
        }

        visit_type_mut(self, node);
    }
}
