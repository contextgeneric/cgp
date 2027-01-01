use syn::{Generics, Ident, Item, ItemFn, Type, TypeParamBound, Visibility, parse_quote};

use crate::parse_internal;
use crate::types::attributes::FunctionAttributes;
use crate::types::blanket_trait::{BlanketTraitBuilder, LoweredMethod};
use crate::types::cgp_fn::{BuilderStepSource, to_builder_items};
use crate::types::implicits::ImplicitBound;

/// The checked `#[cgp_fn]` input: the function, its implicit bounds, and its attributes.
pub struct PreprocessedItemCgpFn {
    /// The trait's name.
    pub ident: Ident,
    /// The annotated function.
    pub item_fn: ItemFn,
    /// The bounds of the `#[implicit]` arguments, whose reads are in the function's body.
    pub implicit_bounds: Vec<ImplicitBound>,
    /// The function's modifier attributes.
    pub attributes: FunctionAttributes,
    /// The `Self` bounds `#[handle_error]` needs, in order; empty without the attribute.
    pub error_bounds: Vec<TypeParamBound>,
    /// The `Self` bounds `#[handle_log]` needs, in order; empty without the attribute.
    pub log_bounds: Vec<TypeParamBound>,
    /// The function's visibility.
    pub visibility: Visibility,
    /// The function's generics.
    pub generics: Generics,
}

impl PreprocessedItemCgpFn {
    /// Generates the trait, the blanket impl, and the companion items.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let builder = self.to_builder();
        let item_trait = builder.to_item_trait()?;
        let item_impl = builder.to_item_impl()?;

        let mut items = vec![item_trait.into(), item_impl.into()];

        if let Some(builder_attribute) = &self.attributes.builder {
            let ident = &self.ident;
            let type_generics = self.generics.split_for_impl().1;
            let source_trait: Type = parse_internal!(#ident #type_generics);

            let passthrough_attrs = self
                .attributes
                .raw_attributes
                .iter()
                .filter(|attr| !attr.path().is_ident("doc"))
                .cloned()
                .collect();

            items.extend(to_builder_items(&BuilderStepSource {
                builder: builder_attribute,
                source_sig: &self.item_fn.sig,
                source_trait,
                generics: &self.generics,
                vis: &self.visibility,
                use_type: &self.attributes.use_type,
                extend_where: &self.attributes.extend_where,
                passthrough_attrs,
                supertraits: Vec::new(),
            })?);
        }

        Ok(items)
    }

    /// The builder of the trait and the blanket impl, with the function as their one method.
    pub fn to_builder(&self) -> BlanketTraitBuilder<'_> {
        let Self {
            ident,
            item_fn,
            implicit_bounds,
            attributes,
            error_bounds,
            log_bounds,
            visibility,
            generics,
        } = self;

        // The function's doc comment describes the operation, so it stays on the
        // method, where the function's body lands. The trait gets a line of its
        // own, and the method gets one when the function carries no doc, so a
        // crate that enables `missing_docs` reports neither.
        let (doc_attrs, other_attrs): (Vec<_>, Vec<_>) = attributes
            .raw_attributes
            .iter()
            .cloned()
            .partition(|attr| attr.path().is_ident("doc"));

        let fn_ident = &item_fn.sig.ident;

        let mut method_attrs = item_fn.attrs.clone();
        method_attrs.extend(doc_attrs);
        if !method_attrs.iter().any(|attr| attr.path().is_ident("doc")) {
            let method_doc = format!("The `{fn_ident}` operation.");
            method_attrs.push(parse_quote!(#[doc = #method_doc]));
        }

        let mut trait_attrs = other_attrs;
        let trait_doc = format!("The trait for the `{fn_ident}` operation.");
        trait_attrs.push(parse_quote!(#[doc = #trait_doc]));

        let method = LoweredMethod {
            trait_attrs: method_attrs,
            impl_attrs: item_fn.attrs.clone(),
            sig: item_fn.sig.clone(),
            block: (*item_fn.block).clone(),
        };

        BlanketTraitBuilder {
            ident,
            vis: visibility,
            generics,
            attributes,
            trait_attrs,
            impl_attrs: attributes.raw_attributes.clone(),
            supertraits: Vec::new(),
            methods: vec![method],
            assoc_types: Vec::new(),
            error_bounds,
            log_bounds,
            implicit_bounds,
            extra_predicates: Vec::new(),
        }
    }
}
