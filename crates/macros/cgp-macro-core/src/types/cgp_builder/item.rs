use syn::{
    Attribute, Block, FnArg, GenericParam, Ident, Item, ItemFn, Signature, Type, Visibility,
    WherePredicate, parse_quote,
};

use crate::exports::{FinalizeBuild, IsCompositeBuilderStep, PartialData};
use crate::functions::{is_implicit_attr, to_camel_case_str};
use crate::parse_internal;
use crate::types::attributes::{BuilderChains, FunctionAttributes};
use crate::types::blanket_trait::{AssocType, BlanketTraitBuilder, LoweredMethod};
use crate::types::builder::ReturnShape;
use crate::types::cgp_builder::{chain_params, chain_predicates, shared_type_predicates};
use crate::types::implicits::ImplicitArgFields;

/// The parsed `#[cgp_builder]` input.
pub struct ItemCgpBuilder {
    /// The trait name from the attribute, if given.
    pub ident: Option<Ident>,
    /// The annotated function.
    pub item_fn: ItemFn,
}

/// The CGP attributes that a composite rejects, each with the reason its message gives.
const REJECTED_ATTRIBUTES: &[(&str, &str)] = &[
    (
        "builder",
        "makes a `#[cgp_fn]` function a builder step; a `#[cgp_builder]` function chains steps \
         with `#[use_builder]` instead",
    ),
    (
        "uses",
        "adds a bound whose place among a composite's step outputs is unclear; bound a named \
         output in the `where` clause instead",
    ),
    (
        "extend",
        "adds a supertrait whose place among a composite's step outputs is unclear",
    ),
    (
        "extend_where",
        "adds a bound whose place among a composite's step outputs is unclear; bound a named \
         output in the `where` clause instead",
    ),
    ("use_provider", "is not needed to chain builder steps"),
    ("impl_generics", "is not needed to chain builder steps"),
    (
        "handle_error",
        "rewrites calls through `self`, which a composite's first step moves",
    ),
    (
        "handle_log",
        "rewrites calls through `self`, which a composite's first step moves",
    ),
];

impl ItemCgpBuilder {
    /// Generates the composite's trait and its blanket impl.
    ///
    /// Postcondition: `Err` at the offending span for a rejected attribute, an `#[implicit]`
    /// argument, a borrowing or typed receiver, invalid chains, and a last step without a name in
    /// a composite without `#[finalize]`. Otherwise the trait declares `type Output` and the
    /// method with its success type replaced by `Self::Output`, and the impl takes one type
    /// parameter per distinct step output, after `chain_step_names` merges the steps that chains
    /// share, the chains' predicates, and the shared-type bounds. The trait takes
    /// `IsCompositeBuilderStep` as its first supertrait, before any `#[use_type]` supertrait.
    pub fn to_items(&self) -> syn::Result<Vec<Item>> {
        let mut item_fn = self.item_fn.clone();

        let ident = self.ident.clone().unwrap_or_else(|| {
            Ident::new(
                &to_camel_case_str(&item_fn.sig.ident.to_string()),
                item_fn.sig.ident.span(),
            )
        });

        reject_excluded_attributes(&item_fn.attrs)?;
        reject_implicit_arguments(&item_fn.sig)?;
        reject_borrowing_receiver(&item_fn.sig)?;

        let visibility = item_fn.vis.clone();
        item_fn.vis = Visibility::Inherited;

        let attributes = FunctionAttributes::parse(core::mem::take(&mut item_fn.attrs))?;
        let chains = BuilderChains::new(attributes.use_builder.clone())?;
        let finalize = attributes.finalize.is_some();

        if !chains.last_is_named() && !finalize {
            return Err(syn::Error::new(
                chains.chains()[0].span,
                "the last `#[use_builder]` step needs a `=> Name`, which names the composite's \
                 output in its return type, unless the composite has `#[finalize]`",
            ));
        }

        let shape = ReturnShape::parse(&item_fn.sig.output)?;
        let last = chains.last().clone();

        let mut predicates = chain_predicates(&chains)?;
        let outputs = chain_params(&chains);
        predicates.extend(shared_type_predicates(&outputs, &attributes.use_type)?);

        let output_value = if finalize {
            let target = finalize_target(shape.success(), &mut predicates)?;
            predicates.push(parse_internal!(#last: #FinalizeBuild<Target = #target>));
            target
        } else {
            shape.success().clone()
        };

        if finalize {
            *item_fn.block = finalize_block(&item_fn.sig, &shape, &last, &item_fn.block)?;
        }

        let output_type = shape.with_success(parse_internal!(Self::Output));
        item_fn.sig.output = parse_internal!(-> #output_type);

        let generics = core::mem::take(&mut item_fn.sig.generics);

        let mut builder_attributes = FunctionAttributes {
            use_type: attributes.use_type.clone(),
            ..FunctionAttributes::default()
        };
        for output in &outputs {
            let param: GenericParam = parse_internal!(#output);
            builder_attributes.impl_generics.push(param);
        }

        let (doc_attrs, other_attrs): (Vec<Attribute>, Vec<Attribute>) = attributes
            .raw_attributes
            .iter()
            .cloned()
            .partition(|attr| attr.path().is_ident("doc"));

        let fn_ident = &item_fn.sig.ident;
        let mut method_attrs = doc_attrs;
        if method_attrs.is_empty() {
            let method_doc = format!("The `{fn_ident}` composite builder step.");
            method_attrs.push(parse_quote!(#[doc = #method_doc]));
        }

        let mut trait_attrs = other_attrs.clone();
        let trait_doc = format!("The composite builder `{fn_ident}`, which chains builder steps.");
        trait_attrs.push(parse_quote!(#[doc = #trait_doc]));

        let builder = BlanketTraitBuilder {
            ident: &ident,
            vis: &visibility,
            generics: &generics,
            attributes: &builder_attributes,
            trait_attrs,
            impl_attrs: other_attrs,
            supertraits: vec![parse_internal!(#IsCompositeBuilderStep)],
            methods: vec![LoweredMethod {
                trait_attrs: method_attrs,
                impl_attrs: Vec::new(),
                sig: item_fn.sig.clone(),
                block: (*item_fn.block).clone(),
            }],
            assoc_types: vec![AssocType {
                attrs: vec![parse_quote!(#[doc = "The record after the composite's steps."])],
                ident: Ident::new("Output", proc_macro2::Span::call_site()),
                generics: Default::default(),
                bounds: Default::default(),
                value: output_value,
            }],
            error_bounds: &[],
            log_bounds: &[],
            implicit_args: &ImplicitArgFields::default(),
            extra_predicates: predicates,
        };

        Ok(vec![
            builder.to_item_trait()?.into(),
            builder.to_item_impl()?.into(),
        ])
    }
}

/// Rejects each CGP attribute that a composite does not take, at the attribute. The hosts that
/// reject a composite's own attributes use `reject_composite_attributes` instead.
///
/// Postcondition: `Ok` exactly when no attribute in `attrs` is named in `REJECTED_ATTRIBUTES`.
pub fn reject_excluded_attributes(attrs: &[Attribute]) -> syn::Result<()> {
    for attribute in attrs {
        for (name, reason) in REJECTED_ATTRIBUTES {
            if attribute.path().is_ident(name) {
                return Err(syn::Error::new_spanned(
                    attribute,
                    format!("`#[{name}]` {reason}; `#[cgp_builder]` does not take it"),
                ));
            }
        }
    }

    Ok(())
}

/// Rejects an `#[implicit]` argument, whose read from `self` would compete with the first step's
/// move of `self`.
pub fn reject_implicit_arguments(sig: &Signature) -> syn::Result<()> {
    for input in &sig.inputs {
        if let FnArg::Typed(arg) = input
            && let Some(attribute) = arg.attrs.iter().find(|attr| is_implicit_attr(attr))
        {
            return Err(syn::Error::new_spanned(
                attribute,
                "a `#[cgp_builder]` function takes no `#[implicit]` arguments, since its first \
                 step moves `self`; read the field in a step instead",
            ));
        }
    }

    Ok(())
}

/// Rejects a receiver other than `self` and `mut self`: a composite consumes the partial record
/// to continue a build, or takes no receiver to start one.
pub fn reject_borrowing_receiver(sig: &Signature) -> syn::Result<()> {
    if let Some(receiver) = sig.receiver()
        && (receiver.reference.is_some() || receiver.colon_token.is_some())
    {
        return Err(syn::Error::new_spanned(
            receiver,
            "a `#[cgp_builder]` function takes `self` or `mut self` to continue a build, or no \
             receiver to start one, since each step consumes the partial record",
        ));
    }

    Ok(())
}

/// The type a finalizing composite returns, with the predicate it needs. `Self::Target` names the
/// target of the partial record that `self` holds. It becomes `<Self as PartialData>::Target`,
/// and the composite gains `Self: PartialData`. Any other success type, such as `Self` or `App`,
/// stays as written.
fn finalize_target(success: &Type, predicates: &mut Vec<WherePredicate>) -> syn::Result<Type> {
    let self_target: Type = parse_internal!(Self::Target);

    if *success == self_target {
        predicates.push(parse_internal!(Self: #PartialData));
        Ok(parse_internal!(<Self as #PartialData>::Target))
    } else {
        Ok(success.clone())
    }
}

/// The body of a finalizing composite. The user's body runs in a `move` closure, or in an
/// `async move` block in an async composite, and returns the last step's output.
/// `FinalizeBuild::finalize_build` then finishes that output. A `return` or `?` in the body
/// therefore leaves the closure or block with the last step's output, as the body's code expects.
fn finalize_block(
    sig: &Signature,
    shape: &ReturnShape,
    last: &Ident,
    block: &Block,
) -> syn::Result<Block> {
    let last_type: Type = parse_internal!(#last);
    let built_type = shape.with_success(last_type);

    let built = if sig.asyncness.is_some() {
        quote::quote!(async move #block.await)
    } else {
        quote::quote!((move || -> #built_type #block)())
    };

    let finish = match shape {
        ReturnShape::Fallible { .. } => {
            quote::quote!(__built__.map(<#last as #FinalizeBuild>::finalize_build))
        }
        ReturnShape::Plain { .. } => {
            quote::quote!(<#last as #FinalizeBuild>::finalize_build(__built__))
        }
    };

    Ok(parse_internal!({
        let __built__: #built_type = #built;
        #finish
    }))
}
