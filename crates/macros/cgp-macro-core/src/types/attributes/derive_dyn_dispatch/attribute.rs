use syn::Ident;
use syn::parse::{Parse, ParseStream};

/// The `#[derive_dyn_dispatch]` attribute of a component, which asks for a dyn-compatible trait of
/// the values that the component's methods mark with `#[dispatch]`, its blanket impl, and a
/// `UseDynDispatch` provider.
#[derive(Clone, Default)]
pub struct DeriveDynDispatchAttribute {
    /// The dyn-compatible trait's name, when the attribute gives one, as in
    /// `#[derive_dyn_dispatch(Name)]`. Without one, the trait is named `DynDispatch` followed by
    /// the provider trait's name.
    pub dyn_trait_ident: Option<Ident>,
}

impl Parse for DeriveDynDispatchAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.is_empty() {
            return Ok(Self::default());
        }

        let ident: Ident = input.parse()?;

        Ok(Self {
            dyn_trait_ident: Some(ident),
        })
    }
}
