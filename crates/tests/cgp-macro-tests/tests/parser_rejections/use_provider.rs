//! `#[use_provider]` takes a comma-separated list, as `#[uses]` and
//! `#[use_type]` do, and `+` continues the bounds of one provider.
//!
//! A provider without a colon is rejected, since the attribute has no trait to
//! require of it. The expansion of an accepted list is pinned in the
//! `higher_order_providers` target of `cgp-tests`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_provider.md.

use quote::quote;

use super::assert_macro_rejects_with;

const MISSING_BOUND: &str = "expected `:`";

#[test]
fn rejects_provider_without_bound() {
    assert_macro_rejects_with("use_provider without a bound", MISSING_BOUND, || {
        cgp_macro_lib::cgp_impl(
            quote!(new Outer<Inner>),
            quote!(
                #[use_provider(Inner)]
                impl<Inner> AreaCalculator {
                    fn area(&self) -> f64 {
                        Inner::area(self)
                    }
                }
            ),
        )
    });
}

/// A comma ends the bounds of a provider, so what follows it is read as the next
/// provider and not as another bound.
#[test]
fn rejects_bound_after_a_comma() {
    assert_macro_rejects_with("use_provider with `,` for `+`", MISSING_BOUND, || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_provider(Inner: AreaCalculator, PerimeterCalculator)]
                pub fn total<Inner>(&self) -> f64 {
                    todo!()
                }
            ),
        )
    });
}
