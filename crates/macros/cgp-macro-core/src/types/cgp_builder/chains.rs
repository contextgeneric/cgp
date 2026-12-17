use quote::{ToTokens, format_ident};
use syn::{GenericArgument, Ident, Path, PathArguments, Type, WherePredicate};

use crate::parse_internal;
use crate::types::attributes::{BuilderChains, UseBuilderStep};

/// The name of a step's output: its `=> Name`, or, for a chain's unnamed step before the last,
/// `__Chain{chain}Step{step}__`.
///
/// Postcondition: the step's own name when it has one; otherwise a name unique to the chain and
/// the step's position, which differs between chains.
pub fn step_name(chain_index: usize, step_index: usize, step: &UseBuilderStep) -> Ident {
    match &step.output {
        Some(name) => name.clone(),
        None => format_ident!("__Chain{}Step{}__", chain_index, step_index),
    }
}

/// The impl's type parameters that the chains' outputs bind, each once, in the order the chains
/// first name them.
///
/// Postcondition: every step's output name appears once, each chain's last step under
/// `chains.last()`.
pub fn chain_params(chains: &BuilderChains) -> Vec<Ident> {
    let mut params: Vec<Ident> = Vec::new();

    for (chain_index, chain) in chains.chains().iter().enumerate() {
        let steps: Vec<&UseBuilderStep> = chain.steps().collect();

        for (index, step) in steps.iter().enumerate() {
            let name = if index + 1 == steps.len() {
                chains.last().clone()
            } else {
                step_name(chain_index, index, step)
            };

            if !params.contains(&name) {
                params.push(name);
            }
        }
    }

    params
}

/// The step's trait with its `Output` bound to `output`, as `BuildConfig<Output = WithConfig>`.
/// A step path with its own arguments, such as `BuildX<T>`, takes the binding after them, in the
/// same angle brackets.
///
/// Postcondition: `step` with `Output = output` appended to its last segment's angle-bracketed
/// arguments, which the result creates when the segment has none.
pub fn with_output_binding(step: &Path, output: &Ident) -> syn::Result<Path> {
    let mut path = step.clone();
    let binding: GenericArgument = parse_internal!(Output = #output);

    if let Some(segment) = path.segments.last_mut() {
        match &mut segment.arguments {
            PathArguments::AngleBracketed(arguments) => arguments.args.push(binding),
            arguments => *arguments = PathArguments::AngleBracketed(parse_internal!(<#binding>)),
        }
    }

    Ok(path)
}

/// The `where` predicates that chain a composite's steps.
///
/// Postcondition: for each chain, one predicate per step bounds the step's input, `Self` for the
/// first step and the previous step's output after it, by the step's trait with its `Output`
/// bound to the step's output: [`step_name`] before the last step, and `chains.last()` for the
/// last. A predicate that two chains share, compared by its tokens, appears once.
pub fn chain_predicates(chains: &BuilderChains) -> syn::Result<Vec<WherePredicate>> {
    let mut predicates: Vec<WherePredicate> = Vec::new();

    for (chain_index, chain) in chains.chains().iter().enumerate() {
        let steps: Vec<&UseBuilderStep> = chain.steps().collect();
        let mut current: Type = parse_internal!(Self);

        for (index, step) in steps.iter().enumerate() {
            let name = if index + 1 == steps.len() {
                chains.last().clone()
            } else {
                step_name(chain_index, index, step)
            };

            let bound = with_output_binding(&step.step, &name)?;
            push_unique(&mut predicates, parse_internal!(#current: #bound));

            current = parse_internal!(#name);
        }
    }

    Ok(predicates)
}

/// Appends `predicate` unless `predicates` already holds one with the same tokens.
pub fn push_unique(predicates: &mut Vec<WherePredicate>, predicate: WherePredicate) {
    let tokens = predicate.to_token_stream().to_string();

    if !predicates
        .iter()
        .any(|existing| existing.to_token_stream().to_string() == tokens)
    {
        predicates.push(predicate);
    }
}
