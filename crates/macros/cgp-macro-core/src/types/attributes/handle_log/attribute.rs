use syn::spanned::Spanned;
use syn::{Attribute, Block, ImplItem, Meta, Receiver, TypeParamBound};

use crate::visitors::{QualifiedSelf, desugar_log_handlers};

/// A parsed `#[handle_log]` attribute, which `#[cgp_fn]` and `#[cgp_impl]` share. It takes no
/// arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandleLogAttribute;

impl HandleLogAttribute {
    /// Parses a `#[handle_log]` attribute into `slot`, the one parser every host shares, rejecting
    /// arguments and a second attribute on the same item.
    pub fn parse_into(slot: &mut Option<Self>, attribute: &Attribute) -> syn::Result<()> {
        if slot.is_some() {
            return Err(syn::Error::new(
                attribute.span(),
                "handle_log attribute can only be defined once",
            ));
        }

        match &attribute.meta {
            Meta::Path(_) => {
                *slot = Some(Self);
                Ok(())
            }
            meta => Err(syn::Error::new_spanned(
                meta,
                "`#[handle_log]` takes no arguments; the magic macros name their own levels",
            )),
        }
    }

    /// Desugars one body and returns the `Self` bounds it needs, as `desugar_log_handlers` gives
    /// them.
    pub fn desugar_body(
        &self,
        qualified_self: &QualifiedSelf,
        receiver: Option<&Receiver>,
        body: &mut Block,
    ) -> syn::Result<Vec<TypeParamBound>> {
        desugar_log_handlers(qualified_self, receiver, body)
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
