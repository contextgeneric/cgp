//! `chain_step_names` names each step's output and merges the steps that chains share,
//! `chain_predicates` chains a composite's steps from `Self`, `chain_params` lists the impl's type
//! parameters, and `shared_type_predicates` bounds every step output by the composite's
//! `#[use_type]` imports.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/builder_functions.md.

use cgp_macro_core::types::attributes::{BuilderChain, BuilderChains, FunctionAttributes};
use cgp_macro_core::types::cgp_builder::{
    chain_params, chain_predicates, chain_step_names, shared_type_predicates, with_output_binding,
};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse::Parser;
use syn::{Attribute, Ident, Path, parse_quote};

/// The text of a token tree without whitespace, so the comparisons ignore formatting.
fn text(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string().replace(' ', "")
}

/// One chain parsed from the arguments of a `#[use_builder(...)]` attribute.
fn chain(args: &str) -> BuilderChain {
    let tokens: TokenStream = format!("#[use_builder({args})]").parse().unwrap();
    let attribute: Attribute = Attribute::parse_outer.parse2(tokens).unwrap().remove(0);

    BuilderChain::parse_attribute(&attribute).unwrap()
}

/// How a step before a chain's last names its output.
#[derive(Clone, Copy, Debug)]
enum StepName {
    /// A name of the chain's own.
    Own,
    /// No name, so the step takes a hidden name.
    Hidden,
    /// A name that the other chain's step at the same position also takes.
    Shared,
}

/// The arguments of chain `chain_index`: step `i` is `Step{i}`, its output named as `names[i]`
/// gives, and the last step named `Last` when `last_named`.
fn chain_args(chain_index: usize, names: &[StepName], last_named: bool) -> String {
    let mut steps: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(i, name)| match name {
            StepName::Own => format!("Step{i} => Own{chain_index}x{i}"),
            StepName::Hidden => format!("Step{i}"),
            StepName::Shared => format!("Step{i} => Shared{i}"),
        })
        .collect();

    let last = names.len();
    steps.push(if last_named {
        format!("Step{last} => Last")
    } else {
        format!("Step{last}")
    });

    steps.join(", ")
}

/// The reference model of the postconditions, written from the merge rule alone for these
/// shapes, where step `i` of every chain is `Step{i}`: each chain's predicates from `Self` and the
/// impl's parameters in their first order, each once.
///
/// Step `i` of the two chains has the same trait, so the steps merge when their inputs agree,
/// which holds at the first step and after a step whose outputs agree. Two merging steps take the
/// one named output when only one is named, and the first chain's hidden name when neither is. A
/// last output counts as named.
fn model(shapes: &[Vec<StepName>], last_named: bool) -> (Vec<String>, Vec<String>) {
    let last = if last_named { "Last" } else { "__Last__" };

    // Each chain's outputs before any merge, with whether each is named.
    let mut outputs: Vec<Vec<(String, bool)>> = shapes
        .iter()
        .enumerate()
        .map(|(c, names)| {
            (0..=names.len())
                .map(|i| match names.get(i) {
                    None => (last.to_owned(), true),
                    Some(StepName::Own) => (format!("Own{c}x{i}"), true),
                    Some(StepName::Hidden) => (format!("__Chain{c}Step{i}__"), false),
                    Some(StepName::Shared) => (format!("Shared{i}"), true),
                })
                .collect()
        })
        .collect();

    if outputs.len() == 2 {
        let shared_len = outputs[0].len().min(outputs[1].len());

        for i in 0..shared_len {
            let same_input = i == 0 || outputs[0][i - 1].0 == outputs[1][i - 1].0;
            if !same_input {
                break;
            }

            let merged = match (&outputs[0][i], &outputs[1][i]) {
                ((first, false), (_, false)) => Some(first.clone()),
                ((name, true), (_, false)) | ((_, false), (name, true)) => Some(name.clone()),
                _ => None,
            };
            if let Some(name) = merged {
                outputs[0][i].0 = name.clone();
                outputs[1][i].0 = name;
            }
        }
    }

    let mut predicates: Vec<String> = Vec::new();
    let mut params: Vec<String> = Vec::new();

    for chain in &outputs {
        let mut input = "Self".to_owned();

        for (i, (output, _)) in chain.iter().enumerate() {
            let predicate = format!("{input}:Step{i}<Output={output}>");
            if !predicates.contains(&predicate) {
                predicates.push(predicate);
            }
            if !params.contains(output) {
                params.push(output.clone());
            }

            input = output.clone();
        }
    }

    (predicates, params)
}

/// Every list of up to two step names before the last.
fn name_lists() -> Vec<Vec<StepName>> {
    let kinds = [StepName::Own, StepName::Hidden, StepName::Shared];
    let mut lists = vec![Vec::new()];

    for first in kinds {
        lists.push(vec![first]);
        for second in kinds {
            lists.push(vec![first, second]);
        }
    }

    lists
}

// Property: for every composite of one or two chains of one to three steps, each step before the
//   last named, hidden, or shared with the other chain, and every last step named or every last
//   step hidden, `chain_predicates` gives each chain's predicates from `Self` with the steps that
//   both chains share merged, a predicate that both chains share once, and `chain_params` gives
//   each output once in its first order.
// Inputs: the chain shapes form a small domain, which the test enumerates whole; the expected
//   values come from `model`, written from the postconditions.
#[test]
fn chain_predicates_meet_their_postconditions_on_every_small_shape() {
    let lists = name_lists();

    for last_named in [true, false] {
        let mut shapes: Vec<Vec<Vec<StepName>>> =
            lists.iter().map(|list| vec![list.clone()]).collect();
        for first in &lists {
            for second in &lists {
                shapes.push(vec![first.clone(), second.clone()]);
            }
        }

        for shape in shapes {
            let chains: Vec<BuilderChain> = shape
                .iter()
                .enumerate()
                .map(|(c, names)| chain(&chain_args(c, names, last_named)))
                .collect();
            let chains = BuilderChains::new(chains).unwrap();

            let predicates: Vec<String> = chain_predicates(&chains)
                .unwrap()
                .iter()
                .map(text)
                .collect();
            let params: Vec<String> = chain_params(&chains).iter().map(text).collect();
            let (expected_predicates, expected_params) = model(&shape, last_named);

            assert_eq!(
                predicates, expected_predicates,
                "the predicates of {shape:?} with last_named = {last_named}",
            );
            assert_eq!(
                params, expected_params,
                "the parameters of {shape:?} with last_named = {last_named}",
            );
        }
    }
}

// Property: a step path with its own arguments takes the `Output` binding after them, in the same
//   angle brackets, and a path without arguments gains them.
#[test]
fn output_binding_joins_a_step_path_s_own_arguments() {
    let output: Ident = parse_quote!(Built);
    let with_args: Path = parse_quote!(steps::BuildX<'a, T>);
    let without_args: Path = parse_quote!(BuildY);

    assert_eq!(
        text(with_output_binding(&with_args, &output).unwrap()),
        text(quote::quote!(steps::BuildX<'a, T, Output = Built>)),
    );
    assert_eq!(
        text(with_output_binding(&without_args, &output).unwrap()),
        text(quote::quote!(BuildY<Output = Built>)),
    );
}

// Property: for each `#[use_type]` import on `Self`, every output gets one bound that binds each
//   imported type to the context's; an import `in` another context adds none, and a composite
//   without imports gets none.
// Inputs: two imports on `Self`, one of them an equality pin, and one import `in` another context.
#[test]
fn shared_types_bound_every_output_once_per_import() {
    let outputs: Vec<Ident> = vec![parse_quote!(WithConfig), parse_quote!(Built)];
    let attributes = FunctionAttributes::parse(vec![
        parse_quote!(#[use_type(HasErrorType.{Error = String}, HasRuntimeType.Runtime)]),
        parse_quote!(#[use_type(HasFooType.Foo in Other)]),
    ])
    .unwrap();

    let predicates: Vec<String> = shared_type_predicates(&outputs, &attributes.use_type)
        .unwrap()
        .iter()
        .map(text)
        .collect();

    assert_eq!(
        predicates,
        [
            "WithConfig:HasErrorType<Error=<SelfasHasErrorType>::Error>",
            "Built:HasErrorType<Error=<SelfasHasErrorType>::Error>",
            "WithConfig:HasRuntimeType<Runtime=<SelfasHasRuntimeType>::Runtime>",
            "Built:HasRuntimeType<Runtime=<SelfasHasRuntimeType>::Runtime>",
        ],
    );

    let none = FunctionAttributes::default();
    assert!(
        shared_type_predicates(&outputs, &none.use_type)
            .unwrap()
            .is_empty(),
        "a composite without imports gets no bounds",
    );
}

/// The output names that `chain_step_names` gives the chains of `attributes`.
fn step_names(attributes: &[&str]) -> Vec<Vec<String>> {
    let chains = BuilderChains::new(attributes.iter().map(|args| chain(args)).collect()).unwrap();

    chain_step_names(&chains)
        .iter()
        .map(|names| names.iter().map(text).collect())
        .collect()
}

// Property: two chains whose first steps have the same input, `Self`, and the same trait, both
//   unnamed, share the first chain's hidden name, and their predicate appears once.
// Inputs: the author's example, a shared `BuildConfig` before different last steps.
#[test]
fn a_shared_unnamed_step_takes_the_first_chain_s_hidden_name() {
    let chains = BuilderChains::new(vec![
        chain("BuildConfig, BuildDatabase => Built"),
        chain("BuildConfig, BuildReplica => Built"),
    ])
    .unwrap();

    assert_eq!(
        chain_predicates(&chains)
            .unwrap()
            .iter()
            .map(text)
            .collect::<Vec<_>>(),
        [
            "Self:BuildConfig<Output=__Chain0Step0__>",
            "__Chain0Step0__:BuildDatabase<Output=Built>",
            "__Chain0Step0__:BuildReplica<Output=Built>",
        ],
    );
    assert_eq!(
        chain_params(&chains).iter().map(text).collect::<Vec<_>>(),
        ["__Chain0Step0__", "Built"],
    );
}

// Property: a shared step named in one chain and unnamed in the other takes the name, in both
//   chains, whichever chain names it.
#[test]
fn a_named_step_names_the_unnamed_step_it_shares() {
    let expected = [["WithConfig", "Built"], ["WithConfig", "Built"]];

    assert_eq!(
        step_names(&[
            "BuildConfig => WithConfig, BuildDatabase => Built",
            "BuildConfig, BuildReplica => Built",
        ]),
        expected,
    );
    assert_eq!(
        step_names(&[
            "BuildConfig, BuildDatabase => Built",
            "BuildConfig => WithConfig, BuildReplica => Built",
        ]),
        expected,
    );
}

// Property: two shared steps with different names keep both names, since they state two types.
#[test]
fn two_names_on_a_shared_step_stay_apart() {
    assert_eq!(
        step_names(&[
            "BuildConfig => Own0, BuildDatabase => Built",
            "BuildConfig => Own1, BuildReplica => Built",
        ]),
        [["Own0", "Built"], ["Own1", "Built"]],
    );
}

// Property: the steps after a merged step start from one input, so they merge by the same rule,
//   while steps with different traits stay apart.
// Inputs: two chains that share two unnamed steps, then a third step that differs.
#[test]
fn a_merge_cascades_through_the_steps_after_it() {
    assert_eq!(
        step_names(&[
            "BuildConfig, BuildDatabase, BuildCache => Built",
            "BuildConfig, BuildDatabase, BuildReplica => Built",
        ]),
        [
            ["__Chain0Step0__", "__Chain0Step1__", "Built"],
            ["__Chain0Step0__", "__Chain0Step1__", "Built"],
        ],
    );
}

// Property: steps with the same trait but different inputs keep their own names.
// Inputs: the first steps differ, so the second and third steps start from different inputs.
#[test]
fn steps_after_different_inputs_stay_apart() {
    assert_eq!(
        step_names(&[
            "BuildConfig, BuildDatabase, BuildCache => Built",
            "BuildDefaultConfig, BuildDatabase, BuildCache => Built",
        ]),
        [
            ["__Chain0Step0__", "__Chain0Step1__", "Built"],
            ["__Chain1Step0__", "__Chain1Step1__", "Built"],
        ],
    );
}

// Concern: a step that three chains share could pick one of two names for its hidden member, or
//   could leave two hidden members apart.
// Handled: with two named outputs on one input and trait, the named steps keep their names and the
//   hidden steps take the first hidden name; with one named output, every step takes it.
// Property: the postcondition of chain_step_names on steps that more than two chains share.
#[test]
fn a_step_that_three_chains_share_merges_by_its_named_outputs() {
    assert_eq!(
        step_names(&[
            "BuildConfig => Own0, BuildDatabase => Built",
            "BuildConfig => Own1, BuildReplica => Built",
            "BuildConfig, BuildCache => Built",
            "BuildConfig, BuildStorage => Built",
        ]),
        [
            ["Own0", "Built"],
            ["Own1", "Built"],
            ["__Chain2Step0__", "Built"],
            ["__Chain2Step0__", "Built"],
        ],
        "two named outputs on one step",
    );
    assert_eq!(
        step_names(&[
            "BuildConfig, BuildDatabase => Built",
            "BuildConfig => WithConfig, BuildReplica => Built",
            "BuildConfig, BuildCache => Built",
        ]),
        [
            ["WithConfig", "Built"],
            ["WithConfig", "Built"],
            ["WithConfig", "Built"],
        ],
        "one named output on one step",
    );
}

// Concern: a chain's last step can meet an intermediate step of a longer chain with the same input
//   and trait, and the merge then binds the intermediate output to the last output.
// Handled: the last output counts as named, as D14 sets, so the intermediate step takes it, and the
//   longer chain's next step bounds the last output with itself as `Output`. The composite compiles
//   at its definition and fails at every call, as the reference's Known issues states.
// Property: for a named last output and for `#[finalize]`'s `__Last__`, the predicates are
//   `Self: BuildConfig<Output = Last>` and `Last: BuildDatabase<Output = Last>`.
#[test]
fn a_last_step_beside_an_intermediate_merges_into_the_last_output() {
    for (attributes, last) in [
        (
            [
                "BuildConfig => Built",
                "BuildConfig, BuildDatabase => Built",
            ],
            "Built",
        ),
        (["BuildConfig", "BuildConfig, BuildDatabase"], "__Last__"),
    ] {
        let chains =
            BuilderChains::new(attributes.iter().map(|args| chain(args)).collect()).unwrap();

        assert_eq!(
            chain_predicates(&chains)
                .unwrap()
                .iter()
                .map(text)
                .collect::<Vec<_>>(),
            [
                format!("Self:BuildConfig<Output={last}>"),
                format!("{last}:BuildDatabase<Output={last}>"),
            ],
            "the merged predicates under {last}",
        );
        assert_eq!(
            chain_params(&chains).iter().map(text).collect::<Vec<_>>(),
            [last],
        );
    }
}
