use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{ItemImpl, Type, TypeParamBound};

use crate::functions::parse_internal;
use crate::traits::AddTypeParamBounds;
use crate::types::attributes::{CgpImplAttributes, add_error_import};
use crate::types::cgp_impl::{ImplArgs, LoweredCgpImpl, reject_own_associated_types};
use crate::types::implicits::{add_implicit_bounds, lower_implicit_args_in_impl_items};
use crate::visitors::QualifiedSelf;

/// The raw input stage of `#[cgp_impl]`: the parsed attribute args and the
/// `impl` block, before any lowering.
pub struct ItemCgpImpl {
    /// The impl's arguments.
    pub args: ImplArgs,
    /// The impl block.
    pub item_impl: ItemImpl,
}

impl ItemCgpImpl {
    /// Processes the companion attributes and normalizes the impl header,
    /// resolving the provider trait path and context type (inserting `__Context__`
    /// when the `for` clause is omitted), and produces a [`LoweredCgpImpl`].
    pub fn lower(&self) -> syn::Result<LoweredCgpImpl> {
        let mut item_impl = self.item_impl.clone();

        let mut attributes = CgpImplAttributes::parse(&item_impl.attrs)?;
        item_impl.attrs = core::mem::take(&mut attributes.raw_attributes);

        let self_type: Type = parse_internal!(Self);

        let implicit_bounds = lower_implicit_args_in_impl_items(&mut item_impl.items)?;
        reject_own_associated_types(&implicit_bounds, &item_impl.items)?;
        add_implicit_bounds(&implicit_bounds, &mut item_impl.generics)?;
        attributes
            .uses
            .add_type_param_bounds(&self_type, &mut item_impl.generics)?;

        // `#[handle_log]` is lowered first, so `#[handle_error]` then rewrites the magic methods in
        // the log calls' fields and messages; its bounds follow `#[handle_error]`'s.
        let log_bounds = match &attributes.handle_log {
            Some(handle_log) => {
                let qualified_self = self.qualified_self()?;
                handle_log.desugar_impl_items(&qualified_self, &mut item_impl.items)?
            }
            None => Vec::new(),
        };

        // `#[handle_error]` is lowered before `#[use_type]` rewrites the bare `Error` and before
        // the provider rewrite turns `self` and `Self` into the context.
        if let Some(handle_error) = &attributes.handle_error {
            add_error_import(&mut attributes.use_type)?;

            let qualified_self = self.qualified_self()?;
            let bounds = handle_error.desugar_impl_items(&qualified_self, &mut item_impl.items)?;

            if !bounds.is_empty() {
                let bounds = Punctuated::<TypeParamBound, Plus>::from_iter(bounds);
                item_impl
                    .generics
                    .make_where_clause()
                    .predicates
                    .push(parse_internal! { Self: #bounds });
            }
        }

        if !log_bounds.is_empty() {
            let bounds = Punctuated::<TypeParamBound, Plus>::from_iter(log_bounds);
            item_impl
                .generics
                .make_where_clause()
                .predicates
                .push(parse_internal! { Self: #bounds });
        }

        attributes.use_type.transform_item_impl(&mut item_impl)?;
        attributes.use_type.add_late_predicates(
            attributes.use_provider.to_predicates(&self_type)?,
            &mut item_impl.generics,
        )?;

        let default_impls = attributes
            .default_impls
            .to_item_impls(&item_impl.generics, &self.args.provider_type)?;

        let (provider_trait_path, context_type) = match &item_impl.trait_ {
            Some((_, path, _)) => {
                let provider_trait_path = parse_internal(path.to_token_stream())?;
                let context_type = item_impl.self_ty.as_ref().clone();
                (provider_trait_path, context_type)
            }
            None => {
                let provider_trait_path = parse_internal(item_impl.self_ty.to_token_stream())?;
                let context_type = parse_internal! { __Context__ };

                // Insert the context as the leading impl generic. Position 0 is
                // safe even when the impl already has a lifetime, because
                // `syn::Generics::to_tokens` emits lifetimes ahead of type/const
                // parameters. See cgp-knowledge-base/cgp/implementation/README.md,
                // "Generic-parameter insertion and lifetime ordering".
                item_impl
                    .generics
                    .params
                    .insert(0, parse_internal! { #context_type });

                (provider_trait_path, context_type)
            }
        };

        Ok(LoweredCgpImpl {
            args: self.args.clone(),
            item_impl,
            context_type,
            provider_trait_path,
            default_impls,
        })
    }

    /// The context type the expansions of `#[handle_error]` and `#[handle_log]` name, read from the
    /// header alone.
    ///
    /// Postcondition: `QualifiedSelf::SelfType` for the `#[cgp_impl(Self)]` passthrough, whose
    /// `Self` stays as written; otherwise `QualifiedSelf::Type` of the type after `for`, or of
    /// `__Context__`, which `lower` inserts, when the header omits `for`.
    pub fn qualified_self(&self) -> syn::Result<QualifiedSelf> {
        let self_type: Type = parse_internal! { Self };
        if self.args.provider_type == self_type {
            return Ok(QualifiedSelf::SelfType);
        }

        Ok(match &self.item_impl.trait_ {
            Some(_) => QualifiedSelf::Type(self.item_impl.self_ty.clone()),
            None => QualifiedSelf::Type(Box::new(parse_internal! { __Context__ })),
        })
    }
}
