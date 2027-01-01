//! The receiver of each method decides the verdict, whether or not the method is `async`: only
//! `&self`, of any lifetime, passes.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Property: for all receivers r and both values of `async`, a trait whose one method has receiver
//   r passes `check_dyn_component` exactly when r is `&self` or `&'a self`; `async` changes no
//   verdict.
// Inputs: every class of receiver, which form a small domain, each with and without `async`:
//   none, `&self`, `&'a self`, `&mut self`, `self`, `mut self`, `self: &Self`, and
//   `self: Box<Self>`.
// Concern: a check that compared the receiver with the tokens `&self` would reject `&'a self`.
// Handled: `check_dyn_method` reads only the receiver's reference and mutability.
#[test]
fn only_a_ref_self_receiver_passes_with_or_without_async() {
    let receivers = [
        (quote!(fn m(value: u8)), false),
        (quote!(fn m(&self, value: u8)), true),
        (quote!(fn m<'a>(&'a self, value: u8)), true),
        (quote!(fn m(&mut self, value: u8)), false),
        (quote!(fn m(self, value: u8)), false),
        (quote!(fn m(mut self, value: u8)), false),
        (quote!(fn m(self: &Self, value: u8)), false),
        (quote!(fn m(self: Box<Self>, value: u8)), false),
    ];

    for (signature, expected) in receivers {
        for asyncness in [quote!(), quote!(async)] {
            let consumer_trait = quote! {
                pub trait CanM {
                    #asyncness #signature;
                }
            };

            assert_eq!(
                accepts(consumer_trait),
                expected,
                "the verdict on `{asyncness} {signature}`"
            );
        }
    }
}
