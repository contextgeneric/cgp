use quote::{ToTokens, format_ident};
use syn::{GenericArgument, Ident, Path, PathArguments, Type, WherePredicate};

use crate::parse_internal;
use crate::types::attributes::{BuilderChains, UseBuilderStep};

/// The name of a step's output before any merge: its `=> Name`, or, for a chain's unnamed step
/// before the last, `__Chain{chain}Step{step}__`.
///
/// Postcondition: the step's own name when it has one; otherwise a name unique to the chain and
/// the step's position. [`chain_step_names`] may then merge it with another chain's step.
pub fn step_name(chain_index: usize, step_index: usize, step: &UseBuilderStep) -> Ident {
    match &step.output {
        Some(name) => name.clone(),
        None => format_ident!("__Chain{}Step{}__", chain_index, step_index),
    }
}

/// The output name of every step of every chain, by chain and then by step, after merging the
/// steps that chains share.
///
/// A step's name starts as [`step_name`], or `chains.last()` for a chain's last step. A step is
/// keyed by its input, `Self` or the previous step's output, and by its trait path with its
/// arguments. Steps with the same key merge into one name when at most one of them has a named
/// output: that name, or the first step's hidden name when none has. A chain's last output counts
/// as named, `__Last__` included. When several named outputs share a key, they stay apart, and
/// only the hidden ones among them merge. Each pass merges one group, and passes repeat until no
/// step changes, so the steps after a merged step merge by the same rule. Each merge removes a
/// name, so the passes end.
///
/// Postcondition: the result has one name per step of each chain; every chain's last step is
/// `chains.last()`; a named step keeps its name; and steps with the same input and trait keep
/// different names only when two or more named outputs share that input and trait, in which case
/// each named step keeps its name and the hidden ones take one hidden name.
pub fn chain_step_names(chains: &BuilderChains) -> Vec<Vec<Ident>> {
    let initial: Vec<Vec<Ident>> = chains
        .chains()
        .iter()
        .enumerate()
        .map(|(chain_index, chain)| {
            let steps: Vec<&UseBuilderStep> = chain.steps().collect();
            steps
                .iter()
                .enumerate()
                .map(|(index, step)| {
                    if index + 1 == steps.len() {
                        chains.last().clone()
                    } else {
                        step_name(chain_index, index, step)
                    }
                })
                .collect()
        })
        .collect();

    let named: Vec<String> = chains
        .chains()
        .iter()
        .flat_map(|chain| chain.steps().filter_map(|step| step.output.as_ref()))
        .chain(core::iter::once(chains.last()))
        .map(Ident::to_string)
        .collect();

    let step_keys: Vec<Vec<String>> = chains
        .chains()
        .iter()
        .map(|chain| {
            chain
                .steps()
                .map(|step| step.step.to_token_stream().to_string())
                .collect()
        })
        .collect();

    // Each merged name points at the name it merged into; a name without an entry stands.
    let mut merged_into: Vec<(String, Ident)> = Vec::new();

    loop {
        let names: Vec<Vec<Ident>> = initial
            .iter()
            .map(|chain| {
                chain
                    .iter()
                    .map(|name| resolve(&merged_into, name))
                    .collect()
            })
            .collect();

        // The steps grouped by their input and trait, in the order of their first step.
        let mut groups: Vec<((String, String), Vec<Ident>)> = Vec::new();
        for (chain_index, chain) in names.iter().enumerate() {
            for (index, name) in chain.iter().enumerate() {
                let input = match index {
                    0 => "Self".to_owned(),
                    _ => chain[index - 1].to_string(),
                };
                let key = (input, step_keys[chain_index][index].clone());

                match groups.iter_mut().find(|(existing, _)| *existing == key) {
                    Some((_, members)) => members.push(name.clone()),
                    None => groups.push((key, vec![name.clone()])),
                }
            }
        }

        let mut changed = false;
        for (_, members) in &groups {
            let mut named_members: Vec<&Ident> = Vec::new();
            let mut hidden_members: Vec<&Ident> = Vec::new();
            for member in members {
                let list = if named.contains(&member.to_string()) {
                    &mut named_members
                } else {
                    &mut hidden_members
                };
                if !list.contains(&member) {
                    list.push(member);
                }
            }

            let target = match (named_members.as_slice(), hidden_members.first()) {
                ([single], _) => (*single).clone(),
                (_, Some(first)) => (*first).clone(),
                (_, None) => continue,
            };

            for member in hidden_members {
                if *member != target {
                    merged_into.push((member.to_string(), target.clone()));
                    changed = true;
                }
            }

            // Every name in `groups` stood before this group's merges, so the next pass
            // recomputes them before another group merges.
            if changed {
                break;
            }
        }

        if !changed {
            return names;
        }
    }
}

/// The name that `name` has merged into, following each merge, or `name` itself.
fn resolve(merged_into: &[(String, Ident)], name: &Ident) -> Ident {
    let mut current = name.clone();

    while let Some((_, target)) = merged_into.iter().find(|(merged, _)| current == merged) {
        current = target.clone();
    }

    current
}

/// The impl's type parameters that the chains' outputs bind, each once, in the order the chains
/// first name them.
///
/// Postcondition: every name of [`chain_step_names`] appears once, so a merged step's output
/// appears once for all the chains that share it.
pub fn chain_params(chains: &BuilderChains) -> Vec<Ident> {
    let mut params: Vec<Ident> = Vec::new();

    for name in chain_step_names(chains).into_iter().flatten() {
        if !params.contains(&name) {
            params.push(name);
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
/// bound to the step's name from [`chain_step_names`]. A predicate that two chains share, as a
/// merged step's, compared by its tokens, appears once.
pub fn chain_predicates(chains: &BuilderChains) -> syn::Result<Vec<WherePredicate>> {
    let mut predicates: Vec<WherePredicate> = Vec::new();

    for (chain, names) in chains.chains().iter().zip(chain_step_names(chains)) {
        let mut current: Type = parse_internal!(Self);

        for (step, name) in chain.steps().zip(names) {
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
