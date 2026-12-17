//! A trait's method declaration drops the argument patterns that Rust denies in a method without
//! a body: the `mut` of a by-value receiver and of an identifier, and patterns such as `(a, b)`,
//! which become `_`; the impl's method keeps them.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md.

use cgp_macro_core::types::blanket_trait::LoweredMethod;
use quote::ToTokens;
use syn::parse_quote;

fn compact(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string().replace(' ', "")
}

// Concern: a `mut self` receiver, a `mut` argument, or a tuple pattern copied into the trait's
//   declaration fails with `patterns_in_fns_without_body` or `E0642`, as `#[cgp_fn]` with
//   `mut steps: u32` or `(a, b): (u32, u32)` did.
// Handled: LoweredMethod::to_trait_item strips those patterns.
// Property: the postcondition of LoweredMethod::to_trait_item: the trait's signature drops `mut`
//   from `mut self` and `mut steps`, drops `ref` and the subpattern of `ref n @ 1..`, turns
//   `(a, b)` into `_`, keeps `&mut` in `&mut Vec<u32>`, and the impl's signature is unchanged.
#[test]
fn trait_declaration_drops_patterns_and_keeps_mut_references() {
    let method = LoweredMethod {
        trait_attrs: Vec::new(),
        impl_attrs: Vec::new(),
        sig: parse_quote!(
            fn run(mut self, mut steps: u32, (a, b): (u32, u32), ref n @ 1..: u32, log: &mut Vec<u32>) -> u32
        ),
        block: parse_quote!({ steps }),
    };

    assert_eq!(
        compact(&method.to_trait_item().sig),
        "fnrun(self,steps:u32,_:(u32,u32),n:u32,log:&mutVec<u32>)->u32",
    );
    assert_eq!(
        compact(&method.to_impl_item().sig),
        "fnrun(mutself,mutsteps:u32,(a,b):(u32,u32),refn@1..:u32,log:&mutVec<u32>)->u32",
    );
}

// Property: `&mut self` keeps its `mut`, which belongs to the reference rather than a pattern.
#[test]
fn trait_declaration_keeps_a_mutable_reference_receiver() {
    let method = LoweredMethod {
        trait_attrs: Vec::new(),
        impl_attrs: Vec::new(),
        sig: parse_quote!(fn bump(&mut self)),
        block: parse_quote!({}),
    };

    assert_eq!(compact(&method.to_trait_item().sig), "fnbump(&mutself)");
}
