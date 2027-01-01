use proc_macro2::Span;
use syn::{Generics, Ident, ImplItemType, ItemTrait, TraitItem, TraitItemType, WherePredicate};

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
    /// Precondition: apart from the type's own `Self::Name`, a `Self` in a bound of `item` means
    /// the `Self` of the generated impl. For an impl on a provider, take the item of the provider
    /// trait, where the context has taken the place of `Self`. For an impl on the context, take
    /// the item of the consumer trait.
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

    /// Builds the parameter for the associated type that `item_trait` declares, if it has one,
    /// under the precondition of [`new`](Self::new).
    pub fn from_trait(item_trait: &ItemTrait) -> syn::Result<Option<Self>> {
        item_trait
            .items
            .iter()
            .find_map(|item| match item {
                TraitItem::Type(item_type) => Some(Self::new(item_type)),
                _ => None,
            })
            .transpose()
    }

    /// Declares the parameter in an impl's `generics`, behind the present ones, with its bounds.
    pub fn declare_in(&self, generics: &mut Generics) -> syn::Result<()> {
        let ident = &self.ident;
        generics.params.push(parse_internal!(#ident));

        if let Some(predicate) = &self.predicate {
            generics
                .make_where_clause()
                .predicates
                .push(predicate.clone());
        }

        Ok(())
    }
}
