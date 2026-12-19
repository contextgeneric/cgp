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
    /// A `#[cgp_auto_dispatch]` trait: a matched variant calls its payload's own impl of the
    /// trait, with the payload as the receiver. The walk takes no parameter for it.
    OwnTrait,
}

impl DispatchCallee {
    /// The type whose impl of the trait a matched variant calls: `__Inner__` for a provider, or
    /// the payload `__Value__` for the trait's own impl.
    pub fn implementer(&self) -> Type {
        match self {
            DispatchCallee::Provider { .. } => syn::parse_quote!(__Inner__),
            DispatchCallee::OwnTrait => syn::parse_quote!(__Value__),
        }
    }

    /// The parameters that every walk and helper trait takes for the callee: `__Inner__` for a
    /// provider, and none for the trait's own impl.
    pub fn walk_params(&self) -> Vec<GenericParam> {
        match self {
            DispatchCallee::Provider { .. } => vec![syn::parse_quote!(__Inner__)],
            DispatchCallee::OwnTrait => Vec::new(),
        }
    }

    /// The arguments that pass the callee's parameters on, one per [`Self::walk_params`].
    pub fn walk_args(&self) -> Vec<GenericArgument> {
        match self {
            DispatchCallee::Provider { .. } => vec![syn::parse_quote!(__Inner__)],
            DispatchCallee::OwnTrait => Vec::new(),
        }
    }

    /// The bound that a matched variant needs, the implementer's impl of `trait_ident<args>`
    /// with `X = __X__` for each pair of `equalities`, as in
    /// `__Inner__: AreaCalculator<__Value__, Unit = __Unit__>` for a provider or
    /// `__Value__: HasArea<Unit = __Unit__>` for the trait's own impl.
    pub fn variant_bound(
        &self,
        trait_ident: &Ident,
        args: &[GenericArgument],
        equalities: &[(Ident, Ident)],
    ) -> WherePredicate {
        let implementer = self.implementer();
        let args: Vec<GenericArgument> =
            args.iter()
                .cloned()
                .chain(equalities.iter().map(|(ident, param)| -> GenericArgument {
                    syn::parse_quote!(#ident = #param)
                }))
                .collect();
        let trait_path = trait_with_args(trait_ident, &args);

        syn::parse_quote!(#implementer: #trait_path)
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
        let trait_path = trait_with_args(trait_ident, args);
        quote!(< #implementer as #trait_path > :: #item)
    }
}

/// `trait_ident<args>`, or `trait_ident` alone without arguments.
fn trait_with_args(trait_ident: &Ident, args: &[GenericArgument]) -> TokenStream {
    if args.is_empty() {
        quote!(#trait_ident)
    } else {
        quote!(#trait_ident < #(#args),* >)
    }
}
