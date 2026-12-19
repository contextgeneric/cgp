use syn::{Block, GenericParam, Generics, ImplItemType, Signature, Type, WherePredicate};

use super::shape::*;
use super::walk::*;
use crate::exports::HasFields;
use crate::functions::parse_internal;
use crate::types::dispatch::assoc_helper_ident;

/// What the impl that starts the walk needs, apart from its header: its generics with their
/// `where` predicates, its associated types, and its methods, each of which calls its walk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchEntry {
    /// The trait's generics without their defaults, with the callee's parameters and one
    /// parameter per associated type, and the predicates that bound the dispatched type and its
    /// variant list by each walk.
    pub generics: Generics,
    /// `type X = __X__;` for each associated type, which the variant list's helper sets.
    pub assoc_items: Vec<ImplItemType>,
    /// One method per method of the trait, in order.
    pub methods: Vec<DispatchEntryMethod>,
}

/// One method of the impl that starts the walk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchEntryMethod {
    /// The method's signature as the walk's specification gives it, with each argument rebound
    /// by position as `__arg_i__` and without `mut` on its patterns.
    pub signature: Signature,
    /// The call of the method's walk on the variant list, with the marked argument's extractor
    /// in its place.
    pub body: Block,
}

impl TraitShape {
    /// The entry of the walks `walks`, for the impl that starts them.
    pub(super) fn to_entry(&self, walks: &[MethodWalk]) -> syn::Result<DispatchEntry> {
        let param = &self.param;
        let other_args = &self.other_args;
        let callee_args = self.callee.walk_args();
        let assoc_params = self.assoc_params();

        // An impl's generics take no defaults, so the trait's own, as `T = u8`, stay on the trait.
        let mut generics = without_defaults(&self.generics);
        generics.params.extend(self.callee.walk_params());

        for param_ident in &assoc_params {
            generics.params.push(parse_internal!(#param_ident));
        }

        let mut predicates: Vec<WherePredicate> = Vec::new();

        let mut extractor_traits: Vec<Type> = Vec::new();
        for walk in walks {
            let extractor_trait = walk.form.extractor_trait();
            if !extractor_traits.iter().any(|ty| ty == &extractor_trait) {
                extractor_traits.push(extractor_trait);
            }
        }

        predicates.push(parse_internal!(#param: #HasFields #(+ #extractor_traits)*));

        for ((ident, assoc_param), bounds) in self.assoc_types.iter().zip(&self.assoc_bounds) {
            let helper_ident = assoc_helper_ident(&self.trait_ident, ident);
            predicates.push(parse_internal! {
                <#param as #HasFields>::Fields:
                    #helper_ident < #(#other_args,)* #(#callee_args,)* #ident = #assoc_param >
            });

            if !bounds.is_empty() {
                predicates.push(parse_internal!(#assoc_param: #bounds));
            }
        }

        for walk in walks {
            predicates.extend(walk.to_entry_predicates(self)?);
        }

        generics.make_where_clause().predicates.extend(predicates);

        let mut assoc_items = Vec::new();

        for (ident, assoc_param) in &self.assoc_types {
            assoc_items.push(parse_internal!(type #ident = #assoc_param;));
        }

        let mut methods = Vec::new();

        for walk in walks {
            methods.push(walk.to_entry_method(self)?);
        }

        Ok(DispatchEntry {
            generics,
            assoc_items,
            methods,
        })
    }
}

/// `generics` without the defaults of its type and const parameters.
fn without_defaults(generics: &Generics) -> Generics {
    let mut generics = generics.clone();

    for param in &mut generics.params {
        match param {
            GenericParam::Type(type_param) => {
                type_param.eq_token = None;
                type_param.default = None;
            }
            GenericParam::Const(const_param) => {
                const_param.eq_token = None;
                const_param.default = None;
            }
            GenericParam::Lifetime(_) => {}
        }
    }

    generics
}
