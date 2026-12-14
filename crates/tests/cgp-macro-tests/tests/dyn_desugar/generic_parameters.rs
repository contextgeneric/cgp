//! A method's lifetime parameters pass, and its type and const parameters do not, since a
//! dyn-compatible method cannot have them.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Property: for all `&self` methods m, a trait of m passes `check_dyn_component` exactly when m has
//   no type or const parameter; lifetime parameters pass.
// Inputs: one of each kind of generic parameter on an otherwise accepted method, and the same
//   method with all three, whose lifetime comes first.
#[test]
fn only_lifetime_parameters_pass() {
    let methods = [
        (
            quote!(
                fn m<'a>(&self, value: &'a str) -> &'a str;
            ),
            true,
        ),
        (
            quote!(
                fn m<T>(&self, value: T);
            ),
            false,
        ),
        (
            quote!(
                fn m<const N: usize>(&self, value: [u8; N]);
            ),
            false,
        ),
        (
            quote!(
                fn m<'a, T, const N: usize>(&self, value: &'a T);
            ),
            false,
        ),
    ];

    for (method, expected) in methods {
        assert_eq!(
            accepts(quote!(pub trait CanM { #method })),
            expected,
            "the verdict on `{method}`"
        );
    }
}
