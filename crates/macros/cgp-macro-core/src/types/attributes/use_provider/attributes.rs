use syn::{Type, WherePredicate};

use crate::types::attributes::UseProviderAttribute;

/// The `#[use_provider]` imports of a function or impl block.
#[derive(Default, Clone)]
pub struct UseProviderAttributes {
    /// The imports.
    pub attributes: Vec<UseProviderAttribute>,
}

impl UseProviderAttributes {
    /// The `where` predicate of each import, in order, with `self_type` as the context. A predicate
    /// may name a `#[use_type]` import by its alias.
    pub fn to_predicates(&self, self_type: &Type) -> syn::Result<Vec<WherePredicate>> {
        self.attributes
            .iter()
            .map(|use_provider| use_provider.to_provider_bounds(self_type))
            .collect()
    }
}
