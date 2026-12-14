//! An associated type without parameters passes, while a generic associated type and an
//! associated const are rejected, since a dyn-compatible trait cannot have them.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use quote::quote;

use super::accepts;

// Property: for all traits T whose methods pass `check_dyn_method`, T passes `check_dyn_component`
//   exactly when T has no associated const and no generic associated type.
// Inputs: an associated type, which the author's decision *Associated types* accepts; one with a
//   bound and a default; a generic associated type over a lifetime and over a type; and an
//   associated const; each beside an accepted method.
#[test]
fn only_associated_types_without_parameters_pass() {
    let items = [
        (
            quote!(
                type Output;
            ),
            true,
        ),
        (
            quote!(
                type Output: Clone = String;
            ),
            true,
        ),
        (
            quote!(
                type Output<'a>;
            ),
            false,
        ),
        (
            quote!(
                type Output<T>;
            ),
            false,
        ),
        (
            quote!(
                const LIMIT: usize;
            ),
            false,
        ),
    ];

    for (item, expected) in items {
        let consumer_trait = quote! {
            pub trait CanRender {
                #item

                fn render(&self) -> String;
            }
        };

        assert_eq!(accepts(consumer_trait), expected, "the verdict on `{item}`");
    }
}
