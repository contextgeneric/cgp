use syn::Ident;
use syn::parse::{Parse, ParseStream};

/// The `#[derive_dyn]` attribute of a component, which asks for a dyn-compatible trait, its
/// `AsDyn` impl, and a `UseDyn` provider.
#[derive(Clone, Default)]
pub struct DeriveDynAttribute {
    /// The dyn-compatible trait's name, when the attribute gives one, as in `#[derive_dyn(Name)]`.
    /// Without one, the trait is named `Dyn` followed by the provider trait's name.
    pub dyn_trait_ident: Option<Ident>,
}

impl Parse for DeriveDynAttribute {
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
