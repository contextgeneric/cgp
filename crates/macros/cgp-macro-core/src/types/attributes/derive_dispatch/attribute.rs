use syn::{Attribute, Error, Meta};

/// The `#[derive_dispatch]` attribute of a component, which asks for a `UseDispatch` provider
/// that matches each method's `#[dispatch]` value on its enum variant. What the markers say is in
/// the [`DispatchRecords`](crate::types::dispatch::DispatchRecords) that
/// [`extract_dispatch`](crate::types::attributes::extract_dispatch) returns.
#[derive(Clone)]
pub struct DeriveDispatchAttribute;

impl DeriveDispatchAttribute {
    /// Parses the attribute, which takes no arguments.
    pub fn parse_attribute(attribute: &Attribute) -> syn::Result<Self> {
        match &attribute.meta {
            Meta::Path(_) => Ok(Self),
            _ => Err(Error::new_spanned(
                attribute,
                "`#[derive_dispatch]` takes no arguments; mark the dispatched argument or receiver \
                 of each method with `#[dispatch]`",
            )),
        }
    }
}
