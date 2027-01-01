use syn::{Ident, ItemFn, Visibility};

use crate::functions::extract_and_parse_implicit_args;
use crate::names::pascal_case_ident;
use crate::types::attributes::{FunctionAttributes, add_error_import, reject_composite_attributes};
use crate::types::cgp_fn::PreprocessedItemCgpFn;
use crate::visitors::{QualifiedSelf, desugar_log_handlers};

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

        let ident = match &self.ident {
            Some(ident) => ident.clone(),
            None => pascal_case_ident(
                &item_fn.sig.ident,
                "name the trait in the attribute, as `#[cgp_fn(Name)]`",
            )?,
        };

        let visibility = item_fn.vis.clone();
        item_fn.vis = Visibility::Inherited;

        let implicit_args = extract_and_parse_implicit_args(&mut item_fn.sig.inputs)?;
        implicit_args.prepend_to_block(&mut item_fn.block)?;
        let implicit_bounds = implicit_args.bounds()?;

        let mut attributes = FunctionAttributes::parse(core::mem::take(&mut item_fn.attrs))?;
        reject_composite_attributes(
            &attributes.use_builder,
            attributes.finalize.as_ref(),
            "`#[cgp_fn]`",
        )?;

        // `#[handle_log]` is lowered first, so `#[handle_error]` then rewrites the magic methods in
        // the log calls' fields and messages, whichever order the attributes are written in.
        let log_bounds = match &attributes.handle_log {
            Some(_handle_log) => {
                let receiver = item_fn.sig.receiver().cloned();
                desugar_log_handlers(
                    &QualifiedSelf::SelfType,
                    receiver.as_ref(),
                    &mut item_fn.block,
                )?
            }
            None => Vec::new(),
        };

        // `#[handle_error]` is lowered once, here: the error import, when the function lacks
        // one, is added to the `#[use_type]` imports that the trait and the impl both apply, and
        // the body is desugared in place.
        let error_bounds = match &attributes.handle_error {
            Some(handle_error) => {
                add_error_import(&mut attributes.use_type)?;

                let receiver = item_fn.sig.receiver().cloned();
                handle_error.desugar_body(
                    &QualifiedSelf::SelfType,
                    receiver.as_ref(),
                    &mut item_fn.block,
                )?
            }
            None => Vec::new(),
        };

        let generics = core::mem::take(&mut item_fn.sig.generics);

        Ok(PreprocessedItemCgpFn {
            ident,
            item_fn,
            implicit_bounds,
            attributes,
            error_bounds,
            log_bounds,
            visibility,
            generics,
        })
    }
}
