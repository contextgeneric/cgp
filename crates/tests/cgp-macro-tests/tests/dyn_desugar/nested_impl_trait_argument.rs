//! An `impl Trait` nested inside an argument's type is a type parameter too, so it is rejected as a
//! top-level one is, and so is one nested inside the return type.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Concern: a check of the argument's top-level type alone would accept `Option<impl Fn()>`, which
//   is a type parameter that the dyn-compatible trait cannot carry.
// Handled: `check_dyn_method` walks every argument type and the return type with a visitor that
//   finds an `impl Trait` at any depth.
// Property: the property of `check_dyn_component`, for `impl Trait` nested in an argument or the
//   return type.
#[test]
fn nested_impl_trait_is_rejected() {
    let methods = [
        quote!(
            fn m(&self, callback: Option<impl Fn()>);
        ),
        quote!(
            fn m(&self, values: &[(u8, impl Clone)]);
        ),
        quote!(
            fn m(&self) -> Option<impl Iterator<Item = u8>>;
        ),
    ];

    for method in methods {
        assert!(
            !accepts(quote!(pub trait CanM { #method })),
            "`{method}` is rejected"
        );
    }
}
