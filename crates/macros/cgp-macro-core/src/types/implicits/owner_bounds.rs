use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{Generics, Type, TypeParamBound, WherePredicate, parse_quote};

use crate::parse_internal;
use crate::types::implicits::{FieldRead, ImplicitBound};

/// The implicit arguments' bounds on one owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnerBounds {
    /// The type that has the fields.
    pub owner: Type,
    /// The fields.
    pub fields: Vec<FieldRead>,
}

impl OwnerBounds {
    /// The group's predicates: the joined `HasField` bounds of the bare reference reads, then one
    /// predicate for each read through a getter.
    pub fn to_predicates(&self) -> syn::Result<Vec<WherePredicate>> {
        let owner = &self.owner;
        let mut predicates = Vec::new();

        let mut bounds: Punctuated<TypeParamBound, Plus> = Punctuated::new();
        for bound in self.fields.iter().filter_map(FieldRead::to_has_field_bound) {
            bounds.push(parse_internal!(#bound));
        }
        if !bounds.is_empty() {
            predicates.push(parse_internal!(#owner: #bounds));
        }

        predicates.extend(
            self.fields
                .iter()
                .filter_map(|field| field.to_getter_predicate(owner)),
        );

        Ok(predicates)
    }
}

/// The bounds, joined by their owner.
///
/// Postcondition: the groups hold each distinct bound exactly once and nothing else. Each owner has
/// one group. `Self` comes first when it has a bound, and the other owners and the fields of each
/// group keep the order of first use.
pub fn group_by_owner(bounds: &[ImplicitBound]) -> Vec<OwnerBounds> {
    let context: Type = parse_quote!(Self);
    let (on_context, on_others): (Vec<_>, Vec<_>) =
        bounds.iter().partition(|bound| bound.owner == context);

    let mut groups: Vec<OwnerBounds> = Vec::new();
    for ImplicitBound { owner, field } in on_context.into_iter().chain(on_others) {
        match groups.iter_mut().find(|group| group.owner == *owner) {
            Some(group) if group.fields.contains(field) => {}
            Some(group) => group.fields.push(field.clone()),
            None => groups.push(OwnerBounds {
                owner: owner.clone(),
                fields: vec![field.clone()],
            }),
        }
    }

    groups
}

/// Adds the predicates of the implicit arguments' bounds to a `where` clause, in the order of
/// [`group_by_owner`].
pub fn add_implicit_bounds(bounds: &[ImplicitBound], generics: &mut Generics) -> syn::Result<()> {
    for group in group_by_owner(bounds) {
        generics
            .make_where_clause()
            .predicates
            .extend(group.to_predicates()?);
    }

    Ok(())
}
