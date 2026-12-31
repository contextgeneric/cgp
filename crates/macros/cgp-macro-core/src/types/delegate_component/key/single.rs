use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{Attribute, Type};

use crate::types::delegate_component::{EvalDelegateKey, EvaluatedDelegateKey};
use crate::types::generics::ImplGenerics;

/// A single component key: optional generics and a type, evaluating to one
/// keyed impl carrying those generics.
#[derive(Debug, Clone)]
pub struct SingleDelegateKey {
    /// The key's attributes.
    pub attributes: Vec<Attribute>,
    /// The key's generics.
    pub generics: ImplGenerics,
    /// The key's type.
    pub ty: Type,
}

impl Parse for SingleDelegateKey {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let generics = input.parse()?;
        let ty = input.parse()?;

        Ok(Self {
            attributes,
            generics,
            ty,
        })
    }
}

impl EvalDelegateKey for SingleDelegateKey {
    fn eval(&self) -> syn::Result<Vec<EvaluatedDelegateKey>> {
        let key = EvaluatedDelegateKey {
            generics: self.generics.generics.clone(),
            span: self.ty.span(),
            key: self.ty.clone(),
            component: Some(self.ty.clone()),
        };

        Ok(vec![key])
    }
}
