use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Colon, Comma, Plus};
use syn::{
    Error, GenericArgument, Path, PathArguments, Type, TypeParamBound, WherePredicate, parse_quote,
};

use crate::parse_internal;

/// One provider of a `#[use_provider]` list, with its bounds.
#[derive(Clone)]
pub struct UseProviderAttribute {
    /// The provider type.
    pub provider_type: Type,
    /// The colon between the provider and its bounds.
    pub colon: Colon,
    /// The bounds as the author writes them, whose provider traits leave the context out.
    pub bounds: Punctuated<TypeParamBound, Plus>,
}

impl UseProviderAttribute {
    /// Builds the bounds with the context as the leading type argument of each trait.
    pub fn to_type_param_bounds(
        &self,
        context_type: &Type,
    ) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
        let mut bounds = self.bounds.clone();

        for bound in &mut bounds {
            if let TypeParamBound::Trait(bound) = bound {
                insert_context(&mut bound.path, context_type)?;
            }
        }

        Ok(bounds)
    }

    /// Builds the `where` predicate for the provider.
    pub fn to_provider_bounds(&self, context_type: &Type) -> syn::Result<WherePredicate> {
        let provider_type = &self.provider_type;
        let bounds = self.to_type_param_bounds(context_type)?;

        // The re-parse puts a lifetime argument back in front of the context. See
        // cgp-knowledge-base/cgp/implementation/README.md, "Generic-parameter insertion and
        // lifetime ordering".
        let predicate = parse_internal! {
            #provider_type: #bounds
        };

        Ok(predicate)
    }
}

/// Inserts the context as the first argument of the path's last segment.
fn insert_context(path: &mut Path, context_type: &Type) -> syn::Result<()> {
    let Some(segment) = path.segments.last_mut() else {
        return Ok(());
    };

    match &mut segment.arguments {
        PathArguments::None => {
            segment.arguments = PathArguments::AngleBracketed(parse_quote!( <#context_type> ));
        }
        PathArguments::AngleBracketed(arguments) => {
            let context = GenericArgument::Type(context_type.clone());
            arguments.args.insert(0, context);
        }
        PathArguments::Parenthesized(arguments) => {
            return Err(Error::new_spanned(
                arguments,
                "parenthesized generic arguments (`Fn(A) -> B`) are not allowed",
            ));
        }
    }

    Ok(())
}

impl Parse for UseProviderAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let provider_type = input.parse()?;
        let colon = input.parse()?;

        // A comma ends the bounds, since it starts the next provider of the list.
        let mut bounds = Punctuated::new();
        while !input.is_empty() && !input.peek(Comma) {
            bounds.push_value(input.parse()?);
            if !input.peek(Plus) {
                break;
            }
            bounds.push_punct(input.parse()?);
        }

        Ok(Self {
            provider_type,
            colon,
            bounds,
        })
    }
}
