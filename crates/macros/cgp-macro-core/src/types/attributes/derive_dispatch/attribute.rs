use syn::{Attribute, Error, Meta};

use crate::types::attributes::DispatchRecords;

/// The `#[derive_dispatch]` attribute of a component, which asks for a `UseDispatch` provider
/// that matches each method's `#[dispatch]` value on its enum variant.
#[derive(Clone)]
pub struct DeriveDispatchAttribute {
    /// What the preprocessing step recorded from the `#[dispatch]` markers, empty until
    /// [`extract_dispatch`](crate::types::attributes::extract_dispatch) runs.
    pub records: DispatchRecords,
}

impl DeriveDispatchAttribute {
    /// Parses the attribute, which takes no arguments.
    pub fn parse_attribute(attribute: &Attribute) -> syn::Result<Self> {
        match &attribute.meta {
            Meta::Path(_) => Ok(Self {
                records: DispatchRecords::default(),
            }),
            _ => Err(Error::new_spanned(
                attribute,
                "`#[derive_dispatch]` takes no arguments; mark the dispatched argument or receiver \
                 of each method with `#[dispatch]`",
            )),
        }
    }
}
