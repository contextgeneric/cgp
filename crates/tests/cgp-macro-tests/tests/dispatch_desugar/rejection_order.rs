//! Which rejection `extract_dispatch` reports for a trait with several problems, now that it runs
//! the marker pass and then `validate_dispatch`.

use cgp_macro_core::types::attributes::extract_dispatch;
use quote::quote;

use super::parse_trait;

// Property: for every trait with an associated const, `extract_dispatch` reports the const,
//   whatever problems the markers have, as it did when one pass checked both in item order.
// Concern: the marker pass runs before `validate_dispatch`, so a const before a method without
//   a marker could report the marker's error instead.
// Handled: `extract_dispatch` rejects associated consts before the marker pass.
// Inputs: a const before a method without a marker, and a const in a trait without methods.
#[test]
fn reports_an_associated_const_before_any_marker_error() {
    for tokens in [
        quote! {
            pub trait CanEncode<T> {
                const SIZE: usize;
                fn encode(&self, value: &T) -> u8;
            }
        },
        quote! {
            pub trait CanEncode<T> {
                const SIZE: usize;
            }
        },
    ] {
        let error = extract_dispatch(&parse_trait(tokens.clone()), &[])
            .err()
            .unwrap_or_else(|| panic!("`{tokens}` was accepted"));

        assert_eq!(
            error.to_string(),
            "`#[derive_dispatch]` cannot serve a trait with an associated const, since nothing \
             makes the variants agree on its value",
            "the rejection of `{tokens}`",
        );
    }
}
