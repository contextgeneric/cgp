use quote::quote;
use syn::{GenericParam, Generics, Path, Type, WherePredicate};

use crate::exports::{ConcatPath, DelegateComponent, RedirectLookup};
use crate::functions::{ForwardingImpl, parse_internal};
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::path::{PathElement, UniPath};
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// Build the `RedirectLookup` provider impl used by namespaces and `open`. A
    /// component's type parameters extend the lookup path via `ConcatPath`.
    pub fn to_redirect_lookup_impl(&self) -> syn::Result<ItemProviderImpl> {
        let provider_trait = &self.provider_trait;

        let provider_name = &provider_trait.ident;
        let provider_type_generics = provider_trait.generics.split_for_impl().1;

        let provider_trait_path: Path = parse_internal!(#provider_name #provider_type_generics);

        let mut predicates: Vec<WherePredicate> = Vec::new();

        let delegate_constraint =
            if let Some(generic_params) = generic_params_to_path(&self.consumer_trait.generics)? {
                predicates.push(parse_internal! {
                    __Path__: #ConcatPath< #generic_params >
                });

                quote! {
                    #DelegateComponent<<__Path__ as #ConcatPath< #generic_params >>::Output>
                }
            } else {
                quote! {
                    #DelegateComponent<__Path__>
                }
            };

        let delegate_type: Type = parse_internal! {
            < __Components__ as #delegate_constraint > :: Delegate
        };

        predicates.push(parse_internal!(__Components__: #delegate_constraint));
        predicates.push(parse_internal!(#delegate_type : #provider_trait_path));

        let item_impl = ForwardingImpl {
            item_trait: provider_trait,
            self_type: parse_internal!(#RedirectLookup<__Components__, __Path__>),
            callee: delegate_type,
            call_trait: provider_trait_path,
            leading_params: Vec::new(),
            trailing_params: vec![parse_internal!(__Components__), parse_internal!(__Path__)],
            predicates,
        }
        .into_item_impl()?;

        Ok(ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl,
        })
    }
}

/// Collect the component's *type* parameters into a lookup path. Lifetimes and
/// const params are deliberately excluded (only types key the redirect path),
/// so this returns `None` when the component has no type parameters.
fn generic_params_to_path(generics: &Generics) -> syn::Result<Option<UniPath>> {
    let type_params = generics
        .params
        .iter()
        .filter_map(|param| {
            if let GenericParam::Type(type_param) = param {
                Some(type_param.ident.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    if type_params.is_empty() {
        Ok(None)
    } else {
        let mut path = UniPath::default();
        for param in type_params {
            path.elements
                .push(PathElement::Type(parse_internal!(#param)))
        }

        Ok(Some(path))
    }
}
