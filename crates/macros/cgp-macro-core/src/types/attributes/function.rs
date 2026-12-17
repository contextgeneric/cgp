use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Attribute, GenericParam, TypeParamBound, WherePredicate};

use crate::types::attributes::{
    BuilderAttribute, BuilderChain, HandleErrorAttribute, HandleLogAttribute, UseProviderAttribute,
    UseProviderAttributes, UseTypeAttribute, UseTypeAttributes,
};

/// The modifier attributes a `#[cgp_fn]` function carries.
#[derive(Default, Clone)]
pub struct FunctionAttributes {
    /// The `#[extend]` supertraits.
    pub extend: Vec<TypeParamBound>,
    /// The `#[extend_where]` predicates.
    pub extend_where: Vec<WherePredicate>,
    /// The `#[uses]` trait bounds.
    pub uses: Vec<TypeParamBound>,
    /// The `#[use_type]` imports.
    pub use_type: UseTypeAttributes,
    /// The `#[use_provider]` imports.
    pub use_provider: UseProviderAttributes,
    /// The `#[impl_generics]` parameters.
    pub impl_generics: Vec<GenericParam>,
    /// The `#[handle_error]` attribute, when given.
    pub handle_error: Option<HandleErrorAttribute>,
    /// The `#[handle_log]` attribute, when given.
    pub handle_log: Option<HandleLogAttribute>,
    /// The `#[builder]` attribute, when given, which `#[cgp_fn]` and a module's public functions
    /// take.
    pub builder: Option<BuilderAttribute>,
    /// The `#[use_builder]` chains, one per attribute, which `#[cgp_builder]` takes.
    pub use_builder: Vec<BuilderChain>,
    /// The `#[finalize]` attribute, when given, which `#[cgp_builder]` takes.
    pub finalize: Option<Attribute>,
    /// The attributes the macro passes through.
    pub raw_attributes: Vec<Attribute>,
}

impl FunctionAttributes {
    /// Parses the function's modifier attributes.
    pub fn parse(attributes: Vec<Attribute>) -> syn::Result<Self> {
        let mut parsed_attributes = FunctionAttributes::default();

        for attribute in attributes.into_iter() {
            if let Some(ident) = attribute.path().get_ident() {
                if ident == "extend" {
                    let extend_bound = attribute
                        .parse_args_with(Punctuated::<TypeParamBound, Comma>::parse_terminated)?;

                    parsed_attributes.extend.extend(extend_bound);
                } else if ident == "extend_where" {
                    let where_predicates = attribute
                        .parse_args_with(Punctuated::<WherePredicate, Comma>::parse_terminated)?;

                    parsed_attributes.extend_where.extend(where_predicates);
                } else if ident == "uses" {
                    let uses = attribute
                        .parse_args_with(Punctuated::<TypeParamBound, Comma>::parse_terminated)?;

                    parsed_attributes.uses.extend(uses);
                } else if ident == "use_type" {
                    let use_type = attribute
                        .parse_args_with(Punctuated::<UseTypeAttribute, Comma>::parse_terminated)?;

                    parsed_attributes.use_type.attributes.extend(use_type);
                } else if ident == "use_provider" {
                    let use_provider = attribute.parse_args_with(
                        Punctuated::<UseProviderAttribute, Comma>::parse_terminated,
                    )?;

                    parsed_attributes
                        .use_provider
                        .attributes
                        .extend(use_provider);
                } else if ident == "impl_generics" {
                    let impl_generics = attribute
                        .parse_args_with(Punctuated::<GenericParam, Comma>::parse_terminated)?;

                    parsed_attributes.impl_generics.extend(impl_generics);
                } else if ident == "handle_error" {
                    HandleErrorAttribute::parse_into(
                        &mut parsed_attributes.handle_error,
                        &attribute,
                    )?;
                } else if ident == "handle_log" {
                    HandleLogAttribute::parse_into(&mut parsed_attributes.handle_log, &attribute)?;
                } else if ident == "builder" {
                    if parsed_attributes.builder.is_some() {
                        return Err(syn::Error::new_spanned(
                            &attribute,
                            "a function takes one `#[builder]`, which names one builder step",
                        ));
                    }

                    parsed_attributes.builder =
                        Some(BuilderAttribute::parse_attribute(&attribute)?);
                } else if ident == "use_builder" {
                    // Each attribute is one chain; repeated attributes add chains, not steps.
                    parsed_attributes
                        .use_builder
                        .push(BuilderChain::parse_attribute(&attribute)?);
                } else if ident == "finalize" {
                    attribute.meta.require_path_only().map_err(|_| {
                        syn::Error::new_spanned(&attribute, "`#[finalize]` takes no arguments")
                    })?;

                    if parsed_attributes.finalize.is_some() {
                        return Err(syn::Error::new_spanned(
                            &attribute,
                            "a function takes one `#[finalize]`",
                        ));
                    }

                    parsed_attributes.finalize = Some(attribute);
                } else {
                    parsed_attributes.raw_attributes.push(attribute);
                }
            } else {
                parsed_attributes.raw_attributes.push(attribute);
            }
        }

        Ok(parsed_attributes)
    }
}
