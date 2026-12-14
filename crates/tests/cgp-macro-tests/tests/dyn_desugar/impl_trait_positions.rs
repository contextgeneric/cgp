//! An `impl Trait` argument or return type is rejected, `impl Future` included, while the same
//! positions holding a named type or a boxed trait object pass.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Property: for all `&self` methods m without type or const parameters, a trait of m passes
//   `check_dyn_component` exactly when no argument and not the return type of m holds
//   `impl Trait`.
// Inputs: an `impl Trait` argument at the top level, an `impl Iterator` return, and an
//   `impl Future` return, which the author's decision *`impl Future` returns* rejects; then the
//   accepted forms at the same positions: a named argument type, a boxed `dyn` argument and
//   return, and the boxed future that the `async-trait` crate writes, which is a type and not
//   `impl Trait`.
#[test]
fn impl_trait_in_an_argument_or_the_return_type_is_rejected() {
    let methods = [
        (
            quote!(
                fn m(&self, value: impl Into<u8>);
            ),
            false,
        ),
        (
            quote!(
                fn m(&self) -> impl Iterator<Item = u8>;
            ),
            false,
        ),
        (
            quote!(
                fn m(&self) -> impl core::future::Future<Output = u8>;
            ),
            false,
        ),
        (
            quote!(
                fn m(&self, value: u8) -> u8;
            ),
            true,
        ),
        (
            quote!(
                fn m(&self, value: Box<dyn Fn() -> u8>) -> Box<dyn Iterator<Item = u8>>;
            ),
            true,
        ),
        (
            quote!(
                fn m(&self) -> Pin<Box<dyn Future<Output = u8> + Send + 'static>>;
            ),
            true,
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
