use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::{Attribute, Block, ImplItem, Meta, Receiver, Type, TypeParamBound};

use crate::types::attributes::to_source_error_bounds;
use crate::visitors::{QualifiedSelf, desugar_error_handlers};

/// A parsed `#[handle_error]` attribute, which `#[cgp_fn]`, `#[cgp_impl]`, and `#[cgp_module]`
/// share.
#[derive(Default, Clone)]
pub struct HandleErrorAttribute {
    /// The source error types the attribute lists, each needing a raise bound that follows the
    /// receiver of the function it applies to.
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
    /// Postcondition: the result is the raise bound of each listed source error for `receiver`, in
    /// the attribute's order, followed by the bounds `desugar_error_handlers` returns for `body` that
    /// are not already among them. A type that the attribute lists twice gives its bound twice.
    pub fn desugar_body(
        &self,
        qualified_self: &QualifiedSelf,
        receiver: Option<&Receiver>,
        body: &mut Block,
    ) -> syn::Result<Vec<TypeParamBound>> {
        let mut bounds: Vec<TypeParamBound> =
            to_source_error_bounds(receiver.is_some(), self.source_errors.iter())?
                .into_iter()
                .collect();

        for bound in desugar_error_handlers(qualified_self, receiver, body)? {
            if !bounds.contains(&bound) {
                bounds.push(bound);
            }
        }

        Ok(bounds)
    }

    /// Desugars every method of a `#[cgp_impl]` block and returns the `Self` bounds they need.
    ///
    /// Postcondition: the result is the bounds `desugar_body` returns for each method, in the
    /// methods' order; no bound appears twice.
    /// Postcondition: `Err` combines the rejections of every method, in the methods' order.
    pub fn desugar_impl_items(
        &self,
        qualified_self: &QualifiedSelf,
        items: &mut [ImplItem],
    ) -> syn::Result<Vec<TypeParamBound>> {
        let mut bounds: Vec<TypeParamBound> = Vec::new();
        let mut errors: Option<syn::Error> = None;

        for item in items.iter_mut() {
            if let ImplItem::Fn(method) = item {
                let receiver = method.sig.receiver().cloned();
                match self.desugar_body(qualified_self, receiver.as_ref(), &mut method.block) {
                    Ok(method_bounds) => {
                        for bound in method_bounds {
                            if !bounds.contains(&bound) {
                                bounds.push(bound);
                            }
                        }
                    }
                    Err(error) => match &mut errors {
                        Some(errors) => errors.combine(error),
                        None => errors = Some(error),
                    },
                }
            }
        }

        match errors {
            Some(errors) => Err(errors),
            None => Ok(bounds),
        }
    }
}

impl Parse for HandleErrorAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let source_errors = Punctuated::parse_terminated(input)?;

        Ok(Self { source_errors })
    }
}
