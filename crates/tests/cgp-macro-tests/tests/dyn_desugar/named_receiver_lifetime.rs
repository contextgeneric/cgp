//! A receiver with a named lifetime, `&'a self`, is still `&self`, so it passes.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Concern: a check that compared the receiver with the tokens `&self` would reject `&'a self`.
// Handled: `check_dyn_method` reads only the receiver's reference and mutability.
// Property: the property of `check_dyn_component`, for a `&self` receiver of a named lifetime.
#[test]
fn a_named_receiver_lifetime_passes() {
    let consumer_trait = quote! {
        pub trait CanLabel {
            fn label<'a>(&'a self, prefix: &'a str) -> &'a str;
        }
    };

    assert!(accepts(consumer_trait), "`&'a self` is a `&self` receiver");
}
