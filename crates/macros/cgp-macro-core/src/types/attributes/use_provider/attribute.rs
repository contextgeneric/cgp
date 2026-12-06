use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Colon, Plus};
use syn::{Type, TypeParamBound, WherePredicate};

use crate::parse_internal;
use crate::types::ident::PathWithTypeArgs;

#[derive(Clone)]
/// One `#[use_provider]` import.
pub struct UseProviderAttribute {
    /// The context type.
    pub context_type: Type,
    /// The provider type.
    pub provider_type: Type,
    /// The colon between the provider and its bounds.
    pub colon: Colon,
    /// The provider trait bounds.
    pub provider_trait_bounds: Punctuated<PathWithTypeArgs, Plus>,
}

impl UseProviderAttribute {
    /// Builds the bounds with the context as the leading argument.
    pub fn to_type_param_bounds(
        &self,
        context_type: &Type,
    ) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
        let mut bounds = Punctuated::<TypeParamBound, Plus>::new();

        for bound in &self.provider_trait_bounds {
            let mut bound = bound.clone();
            // Insert the context as the inner provider bound's leading type
            // argument. Position 0 sits ahead of any lifetime argument, which the
            // `parse_internal(#bound)` re-parse below normalizes (`syn` re-emits
            // lifetimes first). See cgp-knowledge-base/cgp/implementation/README.md,
            // "Generic-parameter insertion and lifetime ordering".
            bound
                .type_args
                .args
                .insert(0, parse_internal!(#context_type));

            bounds.push(parse_internal!(#bound));
        }

        Ok(bounds)
    }

    /// Builds the `where` predicate for the provider.
    pub fn to_provider_bounds(&self, context_type: &Type) -> syn::Result<WherePredicate> {
        let provider_type = &self.provider_type;
        let bounds = self.to_type_param_bounds(context_type)?;

        let predicate = parse_internal! {
            #provider_type: #bounds
        };

        Ok(predicate)
    }
}

impl Parse for UseProviderAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let context_type = parse_internal!(Self);
        let provider_type = input.parse()?;

        let colon: Colon = input.parse()?;
        let provider_trait_bounds = Punctuated::parse_terminated(input)?;

        Ok(Self {
            context_type,
            provider_type,
            colon,
            provider_trait_bounds,
        })
    }
}
