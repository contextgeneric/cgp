//! Which rejection `extract_dispatch` reports for a trait with several problems, as it runs the
//! marker pass and then `validate_dispatch`.

use cgp_macro_core::types::attributes::extract_dispatch;
use cgp_macro_core::types::dispatch::DispatchMacro;
use quote::quote;

use super::parse_trait;

const CONST_ERROR: &str = "`#[derive_dispatch]` cannot serve a trait with an associated const, \
                           since nothing makes the variants agree on its value";

// Property: `extract_dispatch` reports whichever of a trait's associated const and its marker
//   errors comes first in item order.
// Concern: the marker pass runs before `validate_dispatch`, which also rejects consts, so a const
//   could lose its place in the order to a later method's marker error, or take a place before an
//   earlier one.
// Handled: the marker pass rejects each const at its place among the items.
// Inputs: a const before a method without a marker, a const in a trait without methods, and a
//   method without a marker before a const.
#[test]
fn reports_the_first_of_a_const_and_a_marker_error_in_item_order() {
    let cases = [
        (
            quote! {
                pub trait CanEncode<T> {
                    const SIZE: usize;
                    fn encode(&self, value: &T) -> u8;
                }
            },
            CONST_ERROR,
        ),
        (
            quote! {
                pub trait CanEncode<T> {
                    const SIZE: usize;
                }
            },
            CONST_ERROR,
        ),
        (
            quote! {
                pub trait CanEncode<T> {
                    fn encode(&self, value: &T) -> u8;
                    const SIZE: usize;
                }
            },
            "the method `encode` of a `#[derive_dispatch]` trait needs one `#[dispatch]` marker on \
             its receiver or on one argument",
        ),
    ];

    for (tokens, expected) in cases {
        let error = extract_dispatch(
            &parse_trait(tokens.clone()),
            &[],
            DispatchMacro::DeriveDispatch,
        )
        .err()
        .unwrap_or_else(|| panic!("`{tokens}` was accepted"));

        assert_eq!(error.to_string(), expected, "the rejection of `{tokens}`");
    }
}
