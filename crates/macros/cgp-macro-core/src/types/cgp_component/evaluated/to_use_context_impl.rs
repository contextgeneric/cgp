use syn::Path;

use crate::exports::UseContext;
use crate::functions::{ForwardingImpl, parse_internal};
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// Build the `UseContext` provider impl, which satisfies the provider trait by
    /// routing back through the context's own consumer-trait impl.
    pub fn to_use_context_impl(&self) -> syn::Result<ItemProviderImpl> {
        let component_name = &self.args.component_name;
        let context_type_ident = &self.args.context_ident;

        let consumer_trait_ident = &self.consumer_trait.ident;
        let consumer_trait_generics = self.consumer_trait.generics.split_for_impl().1;

        let consumer_trait_path: Path =
            parse_internal!(#consumer_trait_ident #consumer_trait_generics);

        let item_impl = ForwardingImpl {
            item_trait: &self.provider_trait,
            self_type: parse_internal!(#UseContext),
            callee: parse_internal!(#context_type_ident),
            call_trait: consumer_trait_path.clone(),
            leading_params: Vec::new(),
            trailing_params: Vec::new(),
            predicates: vec![parse_internal!(#context_type_ident : #consumer_trait_path)],
        }
        .into_item_impl()?;

        Ok(ItemProviderImpl {
            component_type: parse_internal!(#component_name),
            item_impl,
        })
    }
}
