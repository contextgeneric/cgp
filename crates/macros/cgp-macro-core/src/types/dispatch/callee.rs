use proc_macro2::TokenStream;
use quote::quote;
use syn::{GenericArgument, GenericParam, Ident, Type, WherePredicate};

use crate::types::dispatch::DispatchTarget;

/// What a matched variant calls, and what the walk takes to name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchCallee {
    /// A `#[derive_dispatch]` component: a matched variant calls the inner provider `__Inner__`,
    /// a parameter of every walk, through the provider trait with the payload in the dispatched
    /// position. The walk dispatches on `target`, the receiver or a type parameter.
    Provider {
        /// What every method dispatches on.
        target: DispatchTarget,
    },
}

impl DispatchCallee {
    /// The type whose impl of the trait a matched variant calls: `__Inner__`.
    pub fn implementer(&self) -> Type {
        match self {
            DispatchCallee::Provider { .. } => syn::parse_quote!(__Inner__),
        }
    }

    /// The parameters that every walk and helper trait takes for the callee: `__Inner__`.
    pub fn walk_params(&self) -> Vec<GenericParam> {
        match self {
            DispatchCallee::Provider { .. } => vec![syn::parse_quote!(__Inner__)],
        }
    }

    /// The arguments that pass the callee's parameters on: `__Inner__`.
    pub fn walk_args(&self) -> Vec<GenericArgument> {
        match self {
            DispatchCallee::Provider { .. } => vec![syn::parse_quote!(__Inner__)],
        }
    }

    /// The bound that a matched variant needs, the implementer's impl of `trait_ident<args>`
    /// with `X = __X__` for each pair of `equalities`, as in
    /// `__Inner__: AreaCalculator<__Value__, Unit = __Unit__>`.
    pub fn variant_bound(
        &self,
        trait_ident: &Ident,
        args: &[GenericArgument],
        equalities: &[(Ident, Ident)],
    ) -> WherePredicate {
        let implementer = self.implementer();
        let args = args.iter().cloned().chain(
            equalities
                .iter()
                .map(|(ident, param)| -> GenericArgument { syn::parse_quote!(#ident = #param) }),
        );

        syn::parse_quote!(#implementer: #trait_ident < #(#args),* >)
    }

    /// The path of the implementer's item `item` in its impl of `trait_ident<args>`, such as a
    /// method a matched variant calls or an associated type a helper reads.
    pub fn item_path(
        &self,
        trait_ident: &Ident,
        args: &[GenericArgument],
        item: &Ident,
    ) -> TokenStream {
        let implementer = self.implementer();
        quote!(< #implementer as #trait_ident < #(#args),* > > :: #item)
    }
}
