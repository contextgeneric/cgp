//! `WalkNames`, which names the walk's parameters for the types of a trait, checked against its
//! postcondition.

use std::collections::BTreeSet;

use cgp_macro_core::types::dispatch::WalkNames;
use quote::quote;
use syn::ItemTrait;

use super::{ident, parse_trait};

/// The parameters that the walk's items declare for themselves, by the walk's document.
const FIXED: [&str; 5] = [
    "__Extractor__",
    "__Tag__",
    "__Value__",
    "__Rest__",
    "__Inner__",
];

// Property: the postcondition of `WalkNames::type_param`: for all sequences of type names, the
//   parameter of `X` is the first of `__X__`, `__X1__`, `__X2__`, … that is no fixed parameter of
//   the walk, no type or const parameter of the trait, not the dispatched parameter, and no
//   earlier result.
// Inputs: every sequence of up to three names from a type for each reason to skip a name, a type
//   for no reason, and `Free1`, whose `__Free1__` is also the second choice for `Free`.
// Concern: two types could take one parameter by different ways, as `Free` numbered and `Free1`
//   plain.
// Handled: each result counts as taken for the later ones, whatever name it came from.
#[test]
fn each_type_takes_the_first_free_parameter() {
    let item_trait: ItemTrait = parse_trait(quote! {
        pub trait Provider<'a, __Context__, T, const __Size__: usize> {}
    });
    let names = ["Value", "Inner", "Context", "Size", "Item", "Free", "Free1"];

    let mut sequences: Vec<Vec<&str>> = vec![Vec::new()];
    for length in 0..3 {
        let longer: Vec<Vec<&str>> = sequences
            .iter()
            .filter(|sequence| sequence.len() == length)
            .flat_map(|sequence| {
                names
                    .iter()
                    .map(move |name| [sequence.as_slice(), &[*name]].concat())
            })
            .collect();
        sequences.extend(longer);
    }

    for sequence in sequences {
        let mut walk_names = WalkNames::new(&item_trait.generics, &ident("__Item__"));
        let mut taken: BTreeSet<String> = ["__Context__", "T", "__Size__", "__Item__"]
            .iter()
            .chain(&FIXED)
            .map(|name| (*name).to_owned())
            .collect();

        for name in &sequence {
            let expected = std::iter::once(format!("__{name}__"))
                .chain((1..).map(|index| format!("__{name}{index}__")))
                .find(|candidate| !taken.contains(candidate))
                .unwrap();

            assert_eq!(
                walk_names.type_param(&ident(name)),
                expected,
                "the parameter of `{name}` in {sequence:?}"
            );
            taken.insert(expected);
        }
    }
}
