//! `BuilderChain::parse_attribute` reads one `#[use_builder]` attribute as one chain, and
//! `BuilderChains::new` checks that a composite's chains end at one output.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/builder_functions.md.

use cgp_macro_core::types::attributes::{BuilderChain, BuilderChains};
use quote::ToTokens;
use syn::{Attribute, parse_quote};

fn chain(attribute: Attribute) -> BuilderChain {
    BuilderChain::parse_attribute(&attribute).unwrap()
}

/// The chain's steps as `Step => Name` or `Step`, without whitespace.
fn steps(chain: &BuilderChain) -> Vec<String> {
    chain
        .steps()
        .map(|step| {
            let path = step.step.to_token_stream().to_string().replace(' ', "");
            match &step.output {
                Some(name) => format!("{path}=>{name}"),
                None => path,
            }
        })
        .collect()
}

// Property: a `#[use_builder]` attribute parses to its steps in order, each with its optional
//   name, and a step path keeps its own arguments.
#[test]
fn use_builder_parses_its_steps_in_order() {
    let parsed = chain(
        parse_quote!(#[use_builder(BuildConfig => WithConfig, BuildDatabase<T>, BuildCache => Built)]),
    );

    assert_eq!(
        steps(&parsed),
        [
            "BuildConfig=>WithConfig",
            "BuildDatabase<T>",
            "BuildCache=>Built"
        ],
    );
    assert_eq!(parsed.last().output.as_ref().unwrap(), "Built");
}

// Property: an empty `#[use_builder]` is rejected, since a chain has at least one step.
#[test]
fn use_builder_rejects_an_empty_chain() {
    let error = BuilderChain::parse_attribute(&parse_quote!(#[use_builder()]))
        .err()
        .unwrap();

    assert_eq!(
        error.to_string(),
        "`#[use_builder]` needs at least one builder step, as in \
         `#[use_builder(BuildConfig => WithConfig)]`",
    );
}

/// The result of `BuilderChains::new` as the last output's name and whether it is named, or the
/// error message.
fn check(chains: Vec<BuilderChain>) -> Result<(String, bool), String> {
    BuilderChains::new(chains)
        .map(|chains| (chains.last().to_string(), chains.last_is_named()))
        .map_err(|error| error.to_string())
}

// Property: the postcondition of BuilderChains::new, on each class of chains: one chain, chains
//   that share their last name, chains that share an intermediate name, chains of different
//   lengths, chains without last names, and the rejections of no chains, differing last names,
//   and a mix of named and unnamed last steps.
#[test]
fn builder_chains_accept_one_last_output_and_reject_the_rest() {
    assert_eq!(
        check(vec![chain(
            parse_quote!(#[use_builder(BuildConfig => Built)])
        )]),
        Ok(("Built".to_owned(), true)),
    );
    assert_eq!(
        check(vec![
            chain(parse_quote!(#[use_builder(BuildConfig => WithConfig, BuildDatabase => Built)])),
            chain(
                parse_quote!(#[use_builder(BuildDefaultConfig => WithConfig, BuildDatabase => Built)])
            ),
        ]),
        Ok(("Built".to_owned(), true)),
    );
    assert_eq!(
        check(vec![
            chain(parse_quote!(#[use_builder(BuildA, BuildB, BuildC => Built)])),
            chain(parse_quote!(#[use_builder(BuildAb, BuildC => Built)])),
        ]),
        Ok(("Built".to_owned(), true)),
    );
    assert_eq!(
        check(vec![
            chain(parse_quote!(#[use_builder(BuildA, BuildB)])),
            chain(parse_quote!(#[use_builder(BuildAb)])),
        ]),
        Ok(("__Last__".to_owned(), false)),
    );
    assert_eq!(
        check(Vec::new()),
        Err(
            "a `#[cgp_builder]` function needs a `#[use_builder(...)]` attribute that declares \
             the builder steps its body calls"
                .to_owned()
        ),
    );
    assert_eq!(
        check(vec![
            chain(parse_quote!(#[use_builder(BuildA => Built)])),
            chain(parse_quote!(#[use_builder(BuildB => Done)])),
        ]),
        Err(
            "every `#[use_builder]` chain must end at the same output, but this chain's last \
             step is named `Done` and the first chain's `Built`; give the last steps one name"
                .to_owned()
        ),
    );
    assert_eq!(
        check(vec![
            chain(parse_quote!(#[use_builder(BuildA)])),
            chain(parse_quote!(#[use_builder(BuildB => Built)])),
        ]),
        Err(
            "either every `#[use_builder]` chain names its last step's output with `=> Name`, \
             or none does; name the last step of each chain"
                .to_owned()
        ),
    );
}
