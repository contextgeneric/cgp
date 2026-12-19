use syn::{Ident, Item, ItemImpl, ItemTrait};

use super::shape::*;
use crate::exports::{Either, Field};
use crate::functions::parse_internal;
use crate::types::dispatch::assoc_helper_ident;

impl TraitShape {
    /// The helper trait for the associated type `assoc_ident` and its `Either` impl, which reads
    /// the type from the first variant's provider.
    pub(super) fn to_assoc_helper(&self, assoc_ident: &Ident) -> syn::Result<Vec<Item>> {
        let helper_ident = assoc_helper_ident(&self.provider_ident, assoc_ident);
        let vis = &self.vis;
        let other_params = &self.other_params;
        let other_args = &self.other_args;
        let other_predicates = &self.other_predicates;
        let value_predicates = self.value_predicates();
        let inner_bound = self.inner_bound(false)?;
        let provider_ident = &self.provider_ident;
        let provider_args = self.provider_args(&parse_internal!(__Value__));

        let helper_trait: ItemTrait = parse_internal! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis trait #helper_ident < #(#other_params,)* __Inner__ >
            where
                #(#other_predicates,)*
            {
                type #assoc_ident;
            }
        };

        let helper_impl: ItemImpl = parse_internal! {
            impl < #(#other_params,)* __Inner__, __Tag__, __Value__, __Rest__ >
                #helper_ident < #(#other_args,)* __Inner__ >
                for #Either < #Field < __Tag__, __Value__ >, __Rest__ >
            where
                #(#other_predicates,)*
                #(#value_predicates,)*
                #inner_bound,
            {
                type #assoc_ident =
                    < __Inner__ as #provider_ident < #(#provider_args),* > > :: #assoc_ident;
            }
        };

        Ok(vec![Item::Trait(helper_trait), Item::Impl(helper_impl)])
    }
}
