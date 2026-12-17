//! `chain_predicates` chains a composite's steps from `Self`, `chain_params` lists the impl's type
//! parameters, and `shared_type_predicates` bounds every step output by the composite's
//! `#[use_type]` imports.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_builder.md.

use cgp_macro_core::types::attributes::{BuilderChain, BuilderChains, FunctionAttributes};
use cgp_macro_core::types::cgp_builder::{
    chain_params, chain_predicates, shared_type_predicates, with_output_binding,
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

/// The reference model of the postconditions, written from the rules alone: each chain's
/// predicates from `Self` and the impl's parameters in their first order, each once.
fn model(shapes: &[Vec<StepName>], last_named: bool) -> (Vec<String>, Vec<String>) {
    let last = if last_named { "Last" } else { "__Last__" };
    let mut predicates: Vec<String> = Vec::new();
    let mut params: Vec<String> = Vec::new();

    for (c, names) in shapes.iter().enumerate() {
        let mut input = "Self".to_owned();

        for i in 0..=names.len() {
            let output = match names.get(i) {
                None => last.to_owned(),
                Some(StepName::Own) => format!("Own{c}x{i}"),
                Some(StepName::Hidden) => format!("__Chain{c}Step{i}__"),
                Some(StepName::Shared) => format!("Shared{i}"),
            };

            let predicate = format!("{input}:Step{i}<Output={output}>");
            if !predicates.contains(&predicate) {
                predicates.push(predicate);
            }
            if !params.contains(&output) {
                params.push(output.clone());
            }

            input = output;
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
//   step hidden, `chain_predicates` gives each chain's predicates from `Self`, a predicate that
//   both chains share once, and `chain_params` gives each output once in its first order.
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
