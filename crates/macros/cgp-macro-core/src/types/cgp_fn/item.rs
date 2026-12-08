use syn::{Ident, ItemFn, Visibility};

use crate::functions::{extract_and_parse_implicit_args, to_camel_case_str};
use crate::types::attributes::{FunctionAttributes, use_error_type_attribute};
use crate::types::cgp_fn::PreprocessedItemCgpFn;
use crate::visitors::QualifiedSelf;

/// The parsed `#[cgp_fn]` input.
pub struct ItemCgpFn {
    /// The trait name from the attribute, if given.
    pub ident: Option<Ident>,
    /// The annotated function.
    pub item_fn: ItemFn,
}

impl ItemCgpFn {
    /// Extracts the implicits and attributes and resolves the trait name.
    pub fn preprocess(&self) -> syn::Result<PreprocessedItemCgpFn> {
        let mut item_fn = self.item_fn.clone();

        let ident = self.ident.clone().unwrap_or_else(|| {
            Ident::new(
                &to_camel_case_str(&item_fn.sig.ident.to_string()),
                item_fn.sig.ident.span(),
            )
        });

        let visibility = item_fn.vis.clone();
        item_fn.vis = Visibility::Inherited;

        let implicit_args = extract_and_parse_implicit_args(&mut item_fn.sig.inputs)?;
        implicit_args.prepend_to_block(&mut item_fn.block)?;

        let mut attributes = FunctionAttributes::parse(core::mem::take(&mut item_fn.attrs))?;

        // `#[handle_error]` is lowered once, here: the error import joins the `#[use_type]`
        // imports that the trait and the impl both apply, and the body is desugared in place.
        let error_bounds = match &attributes.handle_error {
            Some(handle_error) => {
                attributes
                    .use_type
                    .attributes
                    .push(use_error_type_attribute()?);

                let receiver = item_fn.sig.receiver().cloned();
                Some(handle_error.desugar_body(
                    &QualifiedSelf::SelfType,
                    receiver.as_ref(),
                    &mut item_fn.block,
                )?)
            }
            None => None,
        };

        let generics = core::mem::take(&mut item_fn.sig.generics);

        Ok(PreprocessedItemCgpFn {
            ident,
            item_fn,
            implicit_args,
            attributes,
            error_bounds,
            visibility,
            generics,
        })
    }
}
