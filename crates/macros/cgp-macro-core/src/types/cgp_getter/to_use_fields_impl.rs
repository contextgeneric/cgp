use syn::{ImplItem, ItemImpl, Type};

use crate::exports::UseFields;
use crate::functions::parse_internal;
use crate::types::cgp_getter::{ItemCgpGetter, ReceiverMode};
use crate::types::field::{HasFieldBound, Symbol};
use crate::types::getter::{ContextArg, derive_getter_method};
use crate::types::provider_impl::ItemProviderImpl;

impl ItemCgpGetter {
    /// Emits the `UseFields` provider impl.
    pub fn to_use_fields_impl(&self) -> syn::Result<ItemProviderImpl> {
        let provider_trait = &self.item_component.provider_trait;

        let context_type = &self.item_component.args.context_ident;

        let provider_name = &self.item_component.args.provider_ident;

        let component_name = &self.item_component.args.component_name;

        let own_type = self.own_type.as_ref();

        let mut items: Vec<ImplItem> = Vec::new();

        let mut provider_generics = provider_trait.generics.clone();

        if let Some(own_type) = own_type {
            own_type.declare_in(&mut provider_generics)?;
            items.push(own_type.item.clone().into());
        }

        let where_clause = provider_generics.make_where_clause();

        for field in &self.fields {
            let receiver_type = match &field.receiver_mode {
                ReceiverMode::SelfReceiver => parse_internal!(#context_type),
                ReceiverMode::Type(ty) => ty.clone(),
            };

            let field_name = Symbol::from_ident(field.field_name.clone());
            let tag_type: Type = parse_internal!(#field_name);

            let method = derive_getter_method(
                &ContextArg::Type(receiver_type.clone()),
                field,
                &tag_type,
                None,
            )?;

            items.push(method.into());

            let constraint = HasFieldBound {
                field_type: field.type_in_impl(own_type)?,
                field_mut: field.receiver_mut,
                field_mode: field.field_mode.clone(),
                tag_type: tag_type.clone(),
            };

            where_clause
                .predicates
                .push(parse_internal! { #receiver_type: #constraint });
        }

        let (_, type_generics, _) = provider_trait.generics.split_for_impl();
        let (impl_generics, _, where_clause) = provider_generics.split_for_impl();

        let item_impl: ItemImpl = parse_internal! {
            impl #impl_generics #provider_name #type_generics for #UseFields
            #where_clause
            {
                #( #items )*
            }
        };

        Ok(ItemProviderImpl {
            component_type: component_name.to_type(),
            item_impl,
        })
    }
}
