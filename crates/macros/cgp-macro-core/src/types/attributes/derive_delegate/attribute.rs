use proc_macro2::Span;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::{Comma, Gt, Lt, Paren};
use syn::{Error, Ident, ItemImpl, ItemTrait, Path, parenthesized};

use crate::exports::DelegateComponent;
use crate::functions::{ForwardingImpl, parse_internal};

/// One `#[derive_delegate]` table.
#[derive(Clone)]
pub struct DeriveDelegateAttribute {
    /// The wrapper provider's name.
    pub wrapper: Ident,
    /// The dispatch parameters.
    pub params: Punctuated<Ident, Comma>,
}

impl DeriveDelegateAttribute {
    /// Builds the provider impl for the wrapper that the attribute names, such as `UseDelegate`.
    pub fn to_provider_impl(&self, provider_trait: &ItemTrait) -> syn::Result<ItemImpl> {
        let provider_trait_ident = &provider_trait.ident;
        let type_generics = provider_trait.generics.split_for_impl().1;

        let provider_trait_path: Path = parse_internal!(#provider_trait_ident #type_generics);

        let components_ident = Ident::new("__Components__", Span::call_site());
        let delegate_ident = Ident::new("__Delegate__", Span::call_site());

        let wrapper_ident = &self.wrapper;
        let use_delegate_params = &self.params;

        ForwardingImpl {
            item_trait: provider_trait,
            self_type: parse_internal!(#wrapper_ident < #components_ident >),
            callee: parse_internal!(#delegate_ident),
            call_trait: provider_trait_path.clone(),
            leading_params: Vec::new(),
            trailing_params: vec![
                parse_internal!(#components_ident),
                parse_internal!(#delegate_ident),
            ],
            predicates: vec![
                parse_internal! {
                    #components_ident: #DelegateComponent<
                        ( #use_delegate_params ),
                        Delegate = #delegate_ident,
                    >
                },
                parse_internal!(#delegate_ident : #provider_trait_path),
            ],
        }
        .into_item_impl()
    }
}

impl Parse for DeriveDelegateAttribute {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let wrapper: Ident = input.parse()?;

        let _: Lt = input.parse()?;

        let idents = if input.peek(Paren) {
            let body;
            parenthesized!(body in input);
            let idents = Punctuated::parse_terminated(&body)?;
            if idents.is_empty() {
                return Err(Error::new(
                    body.span(),
                    "expect non-empty tuple list of identifiers in use_delegate_spec",
                ));
            }

            idents
        } else {
            let ident: Ident = input.parse()?;
            Punctuated::from_iter([ident])
        };

        let _: Gt = input.parse()?;
        Ok(Self {
            wrapper,
            params: idents,
        })
    }
}
