use syn::spanned::Spanned;
use syn::{Attribute, Error, Item, ItemImpl, ItemTrait, TraitItem, TraitItemType};

use crate::exports::{TypeProvider, UseType, WithProvider};
use crate::parse_internal;
use crate::types::assoc_type_param::AssocTypeParam;
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::cgp_type::type_key_items;
use crate::types::provider_impl::{ItemProviderImpl, ItemProviderImpls};

/// The evaluated `#[cgp_type]` component.
pub struct ItemCgpType {
    /// The component's items.
    pub item_component: EvaluatedCgpComponent,
}

impl ItemCgpType {
    /// Emits the component's items, with the key and its short name in their
    /// [inner module](type_key_items), and after them the `UseType` and `WithProvider` impls.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        if self.item_component.attributes.derive_dyn.is_some() {
            return Err(Error::new_spanned(
                &self.item_component.consumer_trait.ident,
                "`#[derive_dyn]` does not apply to a `#[cgp_type]` trait, which declares an \
                 abstract type and no method to call through a dyn value",
            ));
        }

        let consumer_trait = &self.item_component.consumer_trait;
        let item_type = extract_item_type_from_trait(consumer_trait)?;
        let attributes = consumer_trait.attrs.iter().chain(&item_type.attrs);
        let key_items = type_key_items(
            &self.item_component.provider_trait.ident,
            &consumer_trait.ident,
            &item_type.ident,
            &self.item_component.args.component_name,
            attributes
                .filter(|attr| is_lint_level(attr))
                .cloned()
                .collect(),
        )?;

        let mut items = self.item_component.to_items_with_key(key_items)?;

        let item_impls = self.to_item_provider_impls()?.to_item_impls()?;

        items.extend(item_impls.into_iter().map(Item::from));

        Ok(items)
    }

    /// Emits the `UseType` and `WithProvider` impls, over one parameter that stands for the type.
    pub fn to_item_provider_impls(&self) -> syn::Result<ItemProviderImpls> {
        let context_name = &self.item_component.args.context_ident;
        let component_type = self.item_component.args.component_name.to_type();

        let provider_trait = &self.item_component.provider_trait;
        let provider_trait_name = &provider_trait.ident;

        // The bounds come from the provider trait, where a `Self` for the context is the context
        // already.
        let AssocTypeParam {
            ident: type_param,
            predicate,
            item: type_item,
        } = AssocTypeParam::new(&extract_item_type_from_trait(provider_trait)?)?;

        let mut generics = provider_trait.generics.clone();
        // Insert the abstract type as the leading generic. Position 0 is safe
        // with a lifetime present because `syn::Generics::to_tokens` emits
        // lifetimes first. See
        // cgp-knowledge-base/cgp/implementation/framework.md#the-order-of-lifetimes.
        generics.params.insert(0, parse_internal!(#type_param));

        if let Some(predicate) = predicate {
            generics.make_where_clause().predicates.push(predicate);
        }

        let (_, type_generics, _) = provider_trait.generics.split_for_impl();
        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let use_type_impl: ItemImpl = parse_internal! {
            impl #impl_generics
                #provider_trait_name #type_generics
                for #UseType< #type_param >
            #where_clause
            {
                #type_item
            }
        };

        let use_type_provider = ItemProviderImpl {
            component_type: component_type.clone(),
            item_impl: use_type_impl,
        };

        // Insert the provider as the new leading generic (again position 0, again
        // lifetime-safe via `syn::Generics::to_tokens`; see the note above).
        generics.params.insert(0, parse_internal!(__Provider__));
        generics
            .make_where_clause()
            .predicates
            .push(parse_internal! {
                __Provider__: #TypeProvider< #context_name, #component_type, Type = #type_param >
            });

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let with_provider_impl: ItemImpl = parse_internal! {
            impl #impl_generics
                #provider_trait_name #type_generics
                for #WithProvider< __Provider__ >
            #where_clause
            {
                #type_item
            }
        };

        let with_provider_provider = ItemProviderImpl {
            component_type,
            item_impl: with_provider_impl,
        };

        Ok(ItemProviderImpls {
            items: vec![use_type_provider, with_provider_provider],
        })
    }
}

/// Extracts the single associated type from a type trait.
pub fn extract_item_type_from_trait(consumer_trait: &ItemTrait) -> syn::Result<TraitItemType> {
    if consumer_trait.items.len() != 1 {
        return Err(Error::new(
            consumer_trait.span(),
            "type trait should contain exactly one associated type item",
        ));
    }

    match consumer_trait.items.first() {
        Some(TraitItem::Type(item_type)) => {
            if !item_type.generics.params.is_empty() || item_type.generics.where_clause.is_some() {
                return Err(Error::new(
                    consumer_trait.span(),
                    "generic associated type and where clause are not supported",
                ));
            }

            Ok(item_type.clone())
        }
        _ => Err(Error::new(
            consumer_trait.span(),
            "type trait should contain exactly one associated type item",
        )),
    }
}

/// Whether `attr` sets the level of a lint. `expect` is left out, since it warns on a copy of an
/// item where the lint does not fire.
fn is_lint_level(attr: &Attribute) -> bool {
    ["allow", "warn", "deny", "forbid"]
        .iter()
        .any(|level| attr.path().is_ident(level))
}
