use proc_macro2::Span;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::{Comma, DotDot, FatArrow};
use syn::{Attribute, Error, Ident, LitInt, Path};

use crate::types::field::{FieldName, Index, Symbol};

/// What a builder step inserts into the partial record.
#[derive(Clone)]
pub enum BuilderTarget {
    /// One field, as `#[builder(config => method)]` or `#[builder(0 => method)]` names it.
    Field(FieldName),
    /// Every field of the returned record, as `#[builder(.. => method)]`.
    Record,
}

/// A `#[builder(target => method)]` attribute on a source function.
#[derive(Clone)]
pub struct BuilderAttribute {
    /// What the step inserts.
    pub target: BuilderTarget,
    /// The builder method's name, which the builder trait takes in PascalCase.
    pub method: Ident,
    /// The attribute itself, for the span of a rejection.
    pub attribute: Attribute,
}

/// The arguments of `#[builder(...)]`, without the attribute.
struct BuilderArgs {
    target: BuilderTarget,
    method: Ident,
}

impl Parse for BuilderArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let target = if input.peek(DotDot) {
            input.parse::<DotDot>()?;
            BuilderTarget::Record
        } else if input.peek(LitInt) {
            let index: LitInt = input.parse()?;
            BuilderTarget::Field(FieldName::Index(Index {
                index: index.base10_parse()?,
                span: index.span(),
            }))
        } else {
            let ident: Ident = input.parse().map_err(|error| {
                Error::new(
                    error.span(),
                    "`#[builder]` takes a field name or `..`, then `=>` and the builder method's \
                     name, as in `#[builder(config => build_config)]`",
                )
            })?;
            BuilderTarget::Field(FieldName::Ident(Symbol::from_ident(ident)))
        };

        input.parse::<FatArrow>()?;
        let method: Ident = input.parse()?;

        Ok(Self { target, method })
    }
}

impl BuilderAttribute {
    /// Parses a `#[builder(...)]` attribute.
    pub fn parse_attribute(attribute: &Attribute) -> syn::Result<Self> {
        let BuilderArgs { target, method } = attribute.parse_args()?;

        Ok(Self {
            target,
            method,
            attribute: attribute.clone(),
        })
    }
}

/// One step of a `#[use_builder]` chain: a builder trait, and the name its output takes, if any.
#[derive(Clone)]
pub struct UseBuilderStep {
    /// The builder trait's path, with its own arguments, such as `BuildX<T>`.
    pub step: Path,
    /// The name after `=>`, which binds the step's `Output` to an impl type parameter.
    pub output: Option<Ident>,
}

impl Parse for UseBuilderStep {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let step: Path = input.parse()?;

        let output = if input.peek(FatArrow) {
            input.parse::<FatArrow>()?;
            Some(input.parse()?)
        } else {
            None
        };

        Ok(Self { step, output })
    }
}

/// One `#[use_builder]` chain, which has at least one step by construction.
#[derive(Clone)]
pub struct BuilderChain {
    /// The first step.
    pub first: UseBuilderStep,
    /// The steps after the first, in order.
    pub rest: Vec<UseBuilderStep>,
    /// The span of the attribute that declares the chain.
    pub span: Span,
}

impl BuilderChain {
    /// Parses a `#[use_builder(...)]` attribute as one chain.
    ///
    /// Postcondition: `Ok` exactly when the attribute lists at least one step, each a path with an
    /// optional `=> Name`, separated by commas.
    pub fn parse_attribute(attribute: &Attribute) -> syn::Result<Self> {
        let steps =
            attribute.parse_args_with(Punctuated::<UseBuilderStep, Comma>::parse_terminated)?;
        let mut steps = steps.into_iter();

        let first = steps.next().ok_or_else(|| {
            Error::new_spanned(
                attribute,
                "`#[use_builder]` needs at least one builder step, as in \
                 `#[use_builder(BuildConfig => WithConfig)]`",
            )
        })?;

        Ok(Self {
            first,
            rest: steps.collect(),
            span: attribute.span(),
        })
    }

    /// The chain's steps, in order.
    pub fn steps(&self) -> impl Iterator<Item = &UseBuilderStep> {
        core::iter::once(&self.first).chain(self.rest.iter())
    }

    /// The chain's last step.
    pub fn last(&self) -> &UseBuilderStep {
        self.rest.last().unwrap_or(&self.first)
    }
}

/// The name of a composite's last output when the chains leave it unnamed.
pub const HIDDEN_LAST_OUTPUT: &str = "__Last__";

/// A composite's chains, checked once when its attributes are parsed.
///
/// Invariant: `!self.chains.is_empty()`. Either every chain's last step names `self.last` and
/// `self.last_is_named`, or every chain's last step lacks a name, `self.last` is `__Last__`, and
/// `!self.last_is_named`.
#[derive(Clone)]
pub struct BuilderChains {
    chains: Vec<BuilderChain>,
    last: Ident,
    last_is_named: bool,
}

impl BuilderChains {
    /// Checks the chains, and names the shared last output `__Last__` when the chains leave it
    /// unnamed.
    ///
    /// Postcondition: `Ok` exactly when `chains` is not empty and its chains' last steps either
    /// all name one output or all leave it unnamed.
    pub fn new(chains: Vec<BuilderChain>) -> syn::Result<Self> {
        let Some(first_chain) = chains.first() else {
            return Err(Error::new(
                Span::call_site(),
                "a `#[cgp_builder]` function needs a `#[use_builder(...)]` attribute that declares \
                 the builder steps its body calls",
            ));
        };

        let first_last = first_chain.last().output.clone();

        for chain in &chains[1..] {
            match (&first_last, &chain.last().output) {
                (Some(expected), Some(found)) if expected != found => {
                    return Err(Error::new_spanned(
                        found,
                        format!(
                            "every `#[use_builder]` chain must end at the same output, but this \
                             chain's last step is named `{found}` and the first chain's \
                             `{expected}`; give the last steps one name"
                        ),
                    ));
                }
                (Some(_), None) | (None, Some(_)) => {
                    return Err(Error::new(
                        chain.span,
                        "either every `#[use_builder]` chain names its last step's output with \
                         `=> Name`, or none does; name the last step of each chain",
                    ));
                }
                _ => {}
            }
        }

        let (last, last_is_named) = match first_last {
            Some(name) => (name, true),
            None => (Ident::new(HIDDEN_LAST_OUTPUT, Span::call_site()), false),
        };

        Ok(Self {
            chains,
            last,
            last_is_named,
        })
    }

    /// The chains, in the order of their attributes.
    pub fn chains(&self) -> &[BuilderChain] {
        &self.chains
    }

    /// The parameter that every chain's last output binds to.
    pub fn last(&self) -> &Ident {
        &self.last
    }

    /// Whether the chains name their last output, rather than leaving it hidden.
    pub fn last_is_named(&self) -> bool {
        self.last_is_named
    }
}

/// Rejects the attributes of a composite builder, `#[use_builder]` and `#[finalize]`, on a host
/// that is not `#[cgp_builder]`, such as `#[cgp_fn]`, naming the host in the message.
///
/// Postcondition: `Ok` exactly when `use_builder` is empty and `finalize` is `None`.
pub fn reject_composite_attributes(
    use_builder: &[BuilderChain],
    finalize: Option<&Attribute>,
    host: &str,
) -> syn::Result<()> {
    if let Some(chain) = use_builder.first() {
        return Err(Error::new(
            chain.span,
            format!(
                "`#[use_builder]` declares the steps of a `#[cgp_builder]` function; {host} does \
                 not take it"
            ),
        ));
    }

    if let Some(attribute) = finalize {
        return Err(Error::new_spanned(
            attribute,
            format!(
                "`#[finalize]` finishes a `#[cgp_builder]` function's build; {host} does not take it"
            ),
        ));
    }

    Ok(())
}
