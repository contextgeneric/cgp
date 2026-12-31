use syn::Attribute;
use syn::parse::{Parse, ParseStream};
use syn::token::{At, Bracket};

use crate::types::delegate_component::{
    EvalDelegateKey, EvaluatedDelegateKey, MultiDelegateKey, PathDelegateKey, SingleDelegateKey,
};
use crate::types::generics::ImplGenerics;

/// The left side of a mapping, dispatched on a fork: a leading `@` is a `Path`
/// key, a leading `[` a `Multi` (array) key, otherwise a `Single` key.
#[derive(Debug, Clone)]
pub enum DelegateKey {
    /// A single key.
    Single(SingleDelegateKey),
    /// An array key.
    Multi(MultiDelegateKey),
    /// An `@`-path key.
    Path(PathDelegateKey),
}

impl DelegateKey {
    /// The attributes in front of the key. Those of the elements of an array key are not among
    /// them.
    pub fn attributes_mut(&mut self) -> &mut Vec<Attribute> {
        match self {
            Self::Single(key) => &mut key.attributes,
            Self::Multi(key) => &mut key.attributes,
            Self::Path(key) => &mut key.attributes,
        }
    }
}

impl Parse for DelegateKey {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let fork = input.fork();

        let _attributes = fork.call(Attribute::parse_outer)?;
        let _generics: ImplGenerics = fork.parse()?;

        let key = if fork.peek(At) {
            let path = input.parse()?;
            Self::Path(path)
        } else if fork.peek(Bracket) {
            let keys = input.parse()?;
            Self::Multi(keys)
        } else {
            let key = input.parse()?;
            Self::Single(key)
        };

        Ok(key)
    }
}

impl EvalDelegateKey for DelegateKey {
    fn eval(&self) -> syn::Result<Vec<EvaluatedDelegateKey>> {
        match self {
            Self::Single(key) => key.eval(),
            Self::Multi(key) => key.eval(),
            Self::Path(key) => key.eval(),
        }
    }
}
