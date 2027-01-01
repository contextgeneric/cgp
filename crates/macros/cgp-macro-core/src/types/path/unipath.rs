use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use syn::Type;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{At, Dot};

use crate::exports::{Nil, PathCons};
use crate::types::path::{PathElement, PrefixPath};

/// A type-level path.
#[derive(Debug, Clone, Default)]
pub struct UniPath {
    /// The path's elements.
    pub elements: Punctuated<PathElement, Dot>,
}

impl FromIterator<PathElement> for UniPath {
    fn from_iter<T: IntoIterator<Item = PathElement>>(elements: T) -> Self {
        Self {
            elements: Punctuated::from_iter(elements),
        }
    }
}

impl UniPath {
    /// Appends a type to the path.
    pub fn append_type(&mut self, ty: Type) {
        self.elements.push(PathElement::Type(ty));
    }

    /// Appends a suffix type to the path.
    pub fn to_prefix(self, suffix: Type) -> PrefixPath {
        PrefixPath {
            elements: self.elements,
            suffix,
        }
    }

    /// The first segment that is a type, which names the component of a wiring key.
    pub fn first_type(&self) -> Option<&Type> {
        self.elements.iter().find_map(|element| match element {
            PathElement::Type(ty) => Some(ty),
            PathElement::Symbol(_) => None,
        })
    }

    /// The span of the segments that the user wrote, which the path's own tokens do not have.
    ///
    /// `join` widens it to the whole path on toolchains that support it. On stable, the last
    /// segment stands for the path, since it tells apart the paths that share a prefix.
    pub fn span(&self) -> Span {
        self.elements
            .iter()
            .map(PathElement::span)
            .reduce(|acc, next| acc.join(next).unwrap_or(next))
            .unwrap_or_else(Span::call_site)
    }
}

impl Parse for UniPath {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let _: At = input.parse()?;

        let elements = Punctuated::parse_separated_nonempty(input)?;

        Ok(Self { elements })
    }
}

impl ToTokens for UniPath {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let out = self.elements.iter().rev().fold(
            quote!(#Nil),
            |acc, current| quote!( #PathCons < #current, #acc > ),
        );

        tokens.extend(out)
    }
}
