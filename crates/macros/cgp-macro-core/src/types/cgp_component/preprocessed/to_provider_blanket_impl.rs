use proc_macro2::Span;
use quote::quote;
use syn::{Ident, ItemImpl, ItemTrait, Path, Type};

use crate::exports::{DelegateComponent, IsProviderFor};
use crate::functions::{ForwardingImpl, parse_internal, parse_is_provider_params};
use crate::types::cgp_component::PreprocessedCgpComponent;

impl PreprocessedCgpComponent {
    /// Build the provider trait together with its blanket impl for `__Provider__`,
    /// which inherits the provider trait from whatever `DelegateComponent` names.
    /// Returns both so they share one construction of the provider trait.
    pub fn to_provider_trait_and_blanket_impl(&self) -> syn::Result<(ItemTrait, ItemImpl)> {
        let context_type = &self.args.context_ident;
        let component_name = &self.args.component_name;
        let provider_name = &self.args.provider_ident;

        let provider_trait = self.to_provider_trait()?;

        let provider_type = Ident::new("__Provider__", Span::call_site());

        let delegate_constraint = quote! {
            #DelegateComponent< #component_name >
        };

        let delegate_type: Type = parse_internal! {
            < #provider_type as #delegate_constraint > :: Delegate
        };

        let provider_type_generics = provider_trait.generics.split_for_impl().1;

        let provider_trait_path: Path = parse_internal!(#provider_name #provider_type_generics);

        let is_provider_params = parse_is_provider_params(&self.item_trait.generics)?;

        let blanket_impl = ForwardingImpl {
            item_trait: &provider_trait,
            self_type: parse_internal!(#provider_type),
            callee: delegate_type.clone(),
            call_trait: provider_trait_path.clone(),
            leading_params: vec![parse_internal!(#provider_type)],
            trailing_params: Vec::new(),
            predicates: vec![
                parse_internal! {
                    #provider_type :
                        #delegate_constraint
                        + #IsProviderFor< #component_name, #context_type, ( #is_provider_params ) >
                },
                parse_internal!(#delegate_type : #provider_trait_path),
            ],
        }
        .into_item_impl()?;

        Ok((provider_trait, blanket_impl))
    }
}
