//! Parameter inference agrees with reachability on every graph of a small domain.

use std::collections::BTreeSet;

use cgp_macro_core::types::cgp_module::{TypeMentions, infer_module_type_params};
use syn::Ident;

use super::ident;

// Property: the postcondition of `infer_module_type_params`.
// Inputs: every graph of 3 module types and 2 aliases, each type mentioning any subset of the
//   aliases and any subset of the types; this covers direct, transitive, self, and mutual mentions,
//   cycles of every length up to 3, and types that mention nothing.
#[test]
fn inference_matches_reachability_for_every_small_graph() {
    let types = [ident("A"), ident("B"), ident("C")];
    let order = [ident("Currency"), ident("Quantity")];

    let graphs = all_graphs(&types, &order);
    // Each type picks one of 2^2 alias subsets and one of 2^3 type subsets, independently.
    assert_eq!(
        graphs.len(),
        (4 * 8_usize).pow(3),
        "every graph of the domain is generated"
    );

    for graph in &graphs {
        let inferred = infer_module_type_params(graph, &order);
        assert_eq!(
            inferred.len(),
            graph.len(),
            "one entry per type in {graph:?}"
        );

        for mention in graph {
            let expected = reachable_params(graph, &mention.ident, &order);
            assert_eq!(
                inferred[&mention.ident], expected,
                "parameters of {} in {graph:?}",
                mention.ident
            );
        }
    }
}

/// Every graph over `types` whose mentions are subsets of `params` and of `types`.
fn all_graphs(types: &[Ident], params: &[Ident]) -> Vec<Vec<TypeMentions>> {
    let choices: Vec<(BTreeSet<Ident>, BTreeSet<Ident>)> = subsets(params)
        .into_iter()
        .flat_map(|param_set| {
            subsets(types)
                .into_iter()
                .map(move |type_set| (param_set.clone(), type_set))
        })
        .collect();

    let mut graphs: Vec<Vec<TypeMentions>> = vec![Vec::new()];
    for ty in types {
        graphs = graphs
            .into_iter()
            .flat_map(|graph| {
                choices.iter().map(move |(params, module_types)| {
                    let mut graph = graph.clone();
                    graph.push(TypeMentions {
                        ident: ty.clone(),
                        params: params.clone(),
                        module_types: module_types.clone(),
                    });
                    graph
                })
            })
            .collect();
    }
    graphs
}

/// Every subset of `items`.
fn subsets(items: &[Ident]) -> Vec<BTreeSet<Ident>> {
    (0..1_usize << items.len())
        .map(|mask| {
            items
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, item)| item.clone())
                .collect()
        })
        .collect()
}

/// The independent model: a depth-first search over the module-type mentions from `start`,
/// collecting each visited type's parameters, then `order`'s members among them, in its order.
fn reachable_params(graph: &[TypeMentions], start: &Ident, order: &[Ident]) -> Vec<Ident> {
    let mut visited: BTreeSet<Ident> = BTreeSet::new();
    let mut found: BTreeSet<Ident> = BTreeSet::new();
    let mut stack = vec![start.clone()];

    while let Some(current) = stack.pop() {
        if !visited.insert(current.clone()) {
            continue;
        }
        if let Some(mention) = graph.iter().find(|mention| mention.ident == current) {
            found.extend(mention.params.iter().cloned());
            stack.extend(mention.module_types.iter().cloned());
        }
    }

    order
        .iter()
        .filter(|param| found.contains(param))
        .cloned()
        .collect()
}
