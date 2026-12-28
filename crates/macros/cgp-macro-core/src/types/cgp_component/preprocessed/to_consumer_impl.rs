use syn::{ItemImpl, Path, WherePredicate};

use crate::functions::{ForwardingImpl, parse_internal};
use crate::types::cgp_component::PreprocessedCgpComponent;
use crate::types::generics::TypeGenerics;

impl PreprocessedCgpComponent {
    /// Build the consumer blanket impl: any context implementing the provider
    /// trait for itself gets the consumer trait, forwarding each method to it.
    pub fn to_consumer_item_impl(&self) -> syn::Result<ItemImpl> {
        let consumer_trait = &self.item_trait;
        let provider_ident = &self.args.provider_ident;
        let context_type_ident = &self.args.context_ident;

        let provider_trait_path: Path = {
            let mut provider_type_generics = TypeGenerics::try_from(&consumer_trait.generics)?;
            // Insert the context as the leading type argument. Position 0 sits
            // ahead of any lifetime argument, which the `parse_internal` re-parse
            // on the next line normalizes (`syn` re-emits lifetimes first). See
            // cgp-knowledge-base/cgp/implementation/README.md, "Generic-parameter insertion and
            // lifetime ordering".
            provider_type_generics
                .generics
                .params
                .insert(0, parse_internal!(#context_type_ident));

            parse_internal!(#provider_ident #provider_type_generics)
        };

        let mut predicates: Vec<WherePredicate> = Vec::new();

        if !consumer_trait.supertraits.is_empty() {
            let supertrait_constraints = &consumer_trait.supertraits;

            predicates.push(parse_internal!(#context_type_ident : #supertrait_constraints));
        }

        predicates.push(parse_internal!(#context_type_ident : #provider_trait_path));

        ForwardingImpl {
            item_trait: consumer_trait,
            self_type: parse_internal!(#context_type_ident),
            callee: parse_internal!(#context_type_ident),
            call_trait: provider_trait_path,
            leading_params: vec![parse_internal!(#context_type_ident)],
            trailing_params: Vec::new(),
            predicates,
        }
        .into_item_impl()
    }
}
