//! `#[cgp_impl]` rejects inputs it cannot lower into a provider: an attribute
//! with no provider name, a `#[cgp_impl(Self)]` block missing its `for` clause,
//! a non-`impl` item, and a source of an `#[implicit]` argument whose type the
//! block defines.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_impl.md (Tests) for these failure
//! cases, and cgp-knowledge-base/cgp/reference/macros/cgp_impl.md for the user-facing semantics.

use quote::quote;

use super::{assert_macro_rejects, assert_macro_rejects_with};

#[test]
fn rejects_missing_provider_name() {
    // The attribute must name the provider type; an empty argument list has
    // nothing to place in the generated provider impl's `Self` position.
    assert_macro_rejects("cgp_impl with no provider name", || {
        cgp_macro_lib::cgp_impl(
            quote!(),
            quote!(
                impl Greeter {
                    fn greet(&self) {}
                }
            ),
        )
    });
}

#[test]
fn rejects_self_provider_without_for_clause() {
    // The `#[cgp_impl(Self)]` passthrough emits the block as a direct
    // consumer-trait impl, which needs an explicit `for Context`; without it
    // there is no concrete context to implement the trait on.
    assert_macro_rejects("cgp_impl(Self) without a for clause", || {
        cgp_macro_lib::cgp_impl(
            quote!(Self),
            quote!(
                impl CanGreet {
                    fn greet(&self) {}
                }
            ),
        )
    });
}

#[test]
fn rejects_non_impl_item() {
    // `#[cgp_impl]` only applies to an `impl` block, so a struct fails at the
    // `ItemImpl` parse before any lowering runs.
    assert_macro_rejects("cgp_impl on a struct", || {
        cgp_macro_lib::cgp_impl(
            quote!(GreetHello),
            quote!(
                pub struct NotAnImpl;
            ),
        )
    });
}

#[test]
fn rejects_a_source_whose_type_the_block_defines() {
    // Concern: a bound on `Self::Request` in the `where` clause of the impl that defines `Request`
    // makes the impl depend on itself, which Rust reports as `E0275` and a misleading `E0220`.
    // Handled: reject_own_associated_types finds the type in the source, also inside another type.
    for source in [quote!(Self::Request), quote!(&Wrapper<Self::Request>)] {
        assert_macro_rejects_with(
            "cgp_impl with a source of its own associated type",
            "the source of the implicit argument `user` has the type `Self::Request`, which this \
             impl defines, so the impl's `where` clause would depend on the impl; write the type \
             that `Request` is set to instead",
            || {
                cgp_macro_lib::cgp_impl(
                    quote!(new HandleRequest),
                    quote!(
                        impl<Request> Handler {
                            type Request = Request;

                            fn handle(&self, request: #source, #[implicit(in request)] user: u32) {}
                        }
                    ),
                )
            },
        );
    }
}

#[test]
fn accepts_a_source_beside_its_own_associated_type() {
    // Property: a source is rejected only for an associated type that the block defines. The
    // context's `Self::User`, the parameter `Request`, and an argument that is no source pass.
    let result = cgp_macro_lib::cgp_impl(
        quote!(new HandleRequest),
        quote!(
            impl<Request> Handler {
                type Request = Request;

                fn handle(
                    &self,
                    request: Request,
                    user: &Self::User,
                    #[implicit(in request)] id: u32,
                    #[implicit(in user)] name: &str,
                ) {
                }

                fn drop_request(&self, request: Self::Request) {}
            }
        ),
    );

    if let Err(error) = result {
        panic!("a source of another type was rejected: {error}");
    }
}
