//! A module type of a module with `#[generics]` takes every module generic, after the other
//! parameters it reaches; without `#[generics]`, its parameters stay the ones it reaches.

use std::collections::BTreeMap;

use cgp_macro_core::types::cgp_module::capture_module_generics;
use syn::Ident;

use super::ident;

// Property: the postcondition of `capture_module_generics`: with no module generics the result
//   equals `reached`; otherwise every entry is its members of `reached` that are not module
//   generics, in their order, followed by exactly the module generics, in their order.
// Inputs: every subset of `[Self, Currency, T, U]`, in that order, as one type's reached list,
//   under the module generics `[]`, `[T]`, and `[T, U]`; the subsets cover a type that reaches
//   nothing, only `Self`, only some module generics, and all of them. The expected lists come from
//   this property, computed by a filter written here, not by the function. The domain holds no
//   lifetime: the capture takes only the type and const generics, which it treats alike by name,
//   so `T` and `U` stand for either kind, while the module's lifetimes reach every type through
//   `ModuleTypeNames::new`, which `lifetime_and_const_generics.rs` checks.
#[test]
fn capture_appends_every_module_generic() {
    let members = ["Self", "Currency", "T", "U"];
    let generic_sets: [&[&str]; 3] = [&[], &["T"], &["T", "U"]];

    for generics in generic_sets {
        let module_generics: Vec<Ident> = generics.iter().map(|name| ident(name)).collect();

        for mask in 0..(1 << members.len()) {
            let reached: Vec<&str> = members
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, name)| *name)
                .collect();
            let input = BTreeMap::from([(ident("X"), reached.iter().map(|n| ident(n)).collect())]);

            let expected: Vec<&str> = if generics.is_empty() {
                reached.clone()
            } else {
                reached
                    .iter()
                    .copied()
                    .filter(|name| !generics.contains(name))
                    .chain(generics.iter().copied())
                    .collect()
            };

            let result = capture_module_generics(input, &module_generics);
            let actual: Vec<String> = result[&ident("X")].iter().map(|i| i.to_string()).collect();
            assert_eq!(
                actual, expected,
                "the parameters of a type that reaches {reached:?} under #[generics{generics:?}]"
            );
        }
    }
}
