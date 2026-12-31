use proc_macro2::Span;
use syn::{Ident, ImplItemType, TraitItemType, WherePredicate};

use crate::functions::parse_internal;
use crate::visitors::replace_self_assoc_type_in_bounds;

/// The parameter that stands for a trait's associated type in a generated impl, so that the impl
/// holds for every type that meets the type's bounds.
pub struct AssocTypeParam {
    /// The parameter, whose reserved name hides no name that the bounds use.
    pub ident: Ident,
    /// The type's bounds on the parameter, or none for a type without bounds.
    pub predicate: Option<WherePredicate>,
    /// The impl's associated type, set to the parameter.
    pub item: ImplItemType,
}

impl AssocTypeParam {
    /// Builds the parameter for `item`.
    ///
    /// Precondition: apart from the type's own `Self::Name`, no bound of `item` names `Self`, which
    /// would be the generated impl's own type. The item of a provider trait meets this, since the
    /// context has taken the place of `Self` there.
    pub fn new(item: &TraitItemType) -> syn::Result<Self> {
        let type_name = &item.ident;
        let ident = Ident::new("__Type__", Span::call_site());
        let bounds = replace_self_assoc_type_in_bounds(item, &ident);

        let predicate = if bounds.is_empty() {
            None
        } else {
            Some(parse_internal!(#ident: #bounds))
        };

        Ok(Self {
            item: parse_internal!(type #type_name = #ident;),
            ident,
            predicate,
        })
    }
}
