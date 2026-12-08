use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::{Attribute, Block, Meta, Receiver, Type, TypeParamBound};

use crate::types::attributes::to_source_error_bounds;
use crate::visitors::{QualifiedSelf, desugar_error_handlers};

/// A parsed `#[handle_error]` attribute, which `#[cgp_fn]` and `#[cgp_impl]` share.
#[derive(Default, Clone)]
pub struct HandleErrorAttribute {
    /// The source error types the attribute lists, each needing a `CanRaiseError` bound.
    pub source_errors: Punctuated<Type, Comma>,
}

impl HandleErrorAttribute {
    /// Parses a `#[handle_error]` or `#[handle_error(...)]` attribute into `slot`, the one parser
    /// every host shares, rejecting a second attribute on the same item.
    pub fn parse_into(slot: &mut Option<Self>, attribute: &Attribute) -> syn::Result<()> {
        if slot.is_some() {
            return Err(syn::Error::new(
                attribute.span(),
                "handle_error attribute can only be defined once",
            ));
        }

        *slot = Some(match &attribute.meta {
            Meta::Path(_) => Self::default(),
            _ => attribute.parse_args()?,
        });

        Ok(())
    }

    /// Desugars one body and returns the `Self` bounds it needs.
    ///
    /// Postcondition: the result is the `CanRaiseError` bound of each listed source error, in the
    /// attribute's order, followed by the bounds `desugar_error_handlers` returns for `body` that
    /// are not already among them; no bound appears twice.
    pub fn desugar_body(
        &self,
        qualified_self: &QualifiedSelf,
        receiver: Option<&Receiver>,
        body: &mut Block,
    ) -> syn::Result<Vec<TypeParamBound>> {
        let mut bounds: Vec<TypeParamBound> = to_source_error_bounds(self.source_errors.iter())?
            .into_iter()
            .collect();

        for bound in desugar_error_handlers(qualified_self, receiver, body)? {
            if !bounds.contains(&bound) {
                bounds.push(bound);
            }
        }

        Ok(bounds)
    }
}

impl Parse for HandleErrorAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let source_errors = Punctuated::parse_terminated(input)?;

        Ok(Self { source_errors })
    }
}
