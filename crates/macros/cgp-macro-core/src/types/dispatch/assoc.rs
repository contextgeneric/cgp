use quote::quote;
use syn::{Item, ItemImpl, ItemTrait};

use super::shape::*;
use crate::exports::{Either, Field};
use crate::functions::parse_internal;
use crate::names::assoc_helper_ident;
use crate::types::dispatch::{DispatchAssocType, is_relaxed};

impl TraitShape {
    /// The helper trait for `assoc_type` and its `Either` impl, which reads the type from what the
    /// first variant calls: its provider, or its payload's own impl. The helper's type takes
    /// `?Sized` where the trait's does.
    pub(super) fn to_assoc_helper(&self, assoc_type: &DispatchAssocType) -> syn::Result<Vec<Item>> {
        let assoc_ident = &assoc_type.ident;
        let helper_ident = assoc_helper_ident(&self.trait_ident, assoc_ident);
        let vis = &self.vis;
        let other_params = &self.other_params;
        let other_args = &self.other_args;
        let other_predicates = &self.other_predicates;
        let value_predicates = self.value_predicates();
        let provider_args = self.provider_args(&parse_internal!(__Value__));
        let variant_bound = self
            .callee
            .variant_bound(&self.trait_ident, &provider_args, &[]);
        let assoc_source = self
            .callee
            .item_path(&self.trait_ident, &provider_args, assoc_ident);
        let relaxed_bound = assoc_type
            .bounds
            .iter()
            .find(|bound| is_relaxed(bound))
            .map(|bound| quote!(: #bound));
        let callee_params = self.callee.walk_params();
        let callee_args = self.callee.walk_args();

        let helper_trait: ItemTrait = parse_internal! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis trait #helper_ident < #(#other_params,)* #(#callee_params),* >
            where
                #(#other_predicates,)*
            {
                type #assoc_ident #relaxed_bound;
            }
        };

        let helper_impl: ItemImpl = parse_internal! {
            impl < #(#other_params,)* #(#callee_params,)* __Tag__, __Value__, __Rest__ >
                #helper_ident < #(#other_args,)* #(#callee_args),* >
                for #Either < #Field < __Tag__, __Value__ >, __Rest__ >
            where
                #(#other_predicates,)*
                #(#value_predicates,)*
                #variant_bound,
            {
                type #assoc_ident = #assoc_source;
            }
        };

        Ok(vec![Item::Trait(helper_trait), Item::Impl(helper_impl)])
    }
}
