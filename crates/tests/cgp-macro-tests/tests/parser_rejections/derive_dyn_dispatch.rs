//! `#[derive_dyn_dispatch]` on a `#[cgp_component]` trait rejects, with a spanned message, every
//! trait shape that a trait object of the dispatched value cannot serve: a marked receiver, a
//! marked argument that is taken by value, a method without a marker or with two, methods that
//! mark different type parameters, the dispatched type elsewhere in a method, a trait without
//! methods, an associated const, a generic associated type, a generic method, a second attribute,
//! and the attribute on a `#[cgp_getter]` or `#[cgp_type]` trait.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dyn_dispatch.md for the shapes it accepts
//! and rejects.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// Expands `#[cgp_component(Encoder)]` on a trait `CanEncode<T, U>` with `attributes` and `items`.
fn expand_with(attributes: TokenStream, items: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_component(
        quote!(Encoder),
        quote! {
            #attributes
            pub trait CanEncode<T, U> {
                #items
            }
        },
    )
}

fn expand(items: TokenStream) -> syn::Result<TokenStream> {
    expand_with(quote!(#[derive_dyn_dispatch]), items)
}

const RECEIVER: &str = "`#[derive_dyn_dispatch]` dispatches on an argument, not on the receiver; \
                        a trait object such as `dyn CanEncode` needs no attribute";

const OWNED: &str = "`#[derive_dyn_dispatch]` needs a borrowed `#[dispatch]` argument, `&T` or \
                     `&mut T`, since `UseDynDispatch` reads the value through a pointer";

// Concern: with both attributes on a trait, one pass reads the markers in the wording of
//   `#[derive_dispatch]`, which accepts a receiver and an owned argument.
// Handled: `DynDispatchSpec::parse` refuses both after that pass.
#[test]
fn rejects_a_marked_receiver_and_an_owned_argument() {
    for attributes in [
        quote!(#[derive_dyn_dispatch]),
        quote!(#[derive_dispatch] #[derive_dyn_dispatch]),
    ] {
        assert_macro_rejects_with("a marked receiver", RECEIVER, || {
            expand_with(
                attributes.clone(),
                quote!(
                    fn encode(#[dispatch] &self) -> u8;
                ),
            )
        });

        assert_macro_rejects_with("an owned argument", OWNED, || {
            expand_with(
                attributes,
                quote!(
                    fn encode(&self, #[dispatch] value: T) -> u8;
                ),
            )
        });
    }
}

// Concern: a marked receiver beside `Self::Error` could get a message that proposes a
//   `#[use_type]` import, which would not help here.
// Handled: the marker pass refuses the receiver before the rest of the signature is read.
#[test]
fn rejects_a_marked_receiver_before_its_signature() {
    assert_macro_rejects_with("a marked receiver with `Self::Error`", RECEIVER, || {
        expand(quote!(
            fn encode(#[dispatch] &self) -> Result<u8, Self::Error>;
        ))
    });
}

#[test]
fn rejects_a_method_without_one_marker() {
    assert_macro_rejects_with(
        "a method without a marker",
        "the method `name` of a `#[derive_dyn_dispatch]` trait needs one `#[dispatch]` marker on \
         an argument",
        || {
            expand(quote! {
                fn encode(&self, #[dispatch] value: &T) -> u8;
                fn name(&self) -> u8;
            })
        },
    );

    assert_macro_rejects_with(
        "a method with two markers",
        "the method `encode` has more than one `#[dispatch]` marker; mark exactly one argument",
        || {
            expand(quote!(
                fn encode(&self, #[dispatch] value: &T, #[dispatch] other: &U) -> u8;
            ))
        },
    );
}

#[test]
fn rejects_methods_that_mark_different_types() {
    assert_macro_rejects_with(
        "methods that mark different type parameters",
        "every method of a `#[derive_dyn_dispatch]` trait must mark an argument of the same type \
         parameter, since a trait object stands for one type",
        || {
            expand(quote! {
                fn encode(&self, #[dispatch] value: &T) -> u8;
                fn size(&self, #[dispatch] value: &U) -> u8;
            })
        },
    );
}

#[test]
fn rejects_the_dispatched_type_elsewhere() {
    for method in [
        quote!(
            fn encode(&self, #[dispatch] value: &T, other: &T) -> u8;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: &T) -> T;
        ),
    ] {
        assert_macro_rejects_with(
            "the dispatched type elsewhere in a method",
            "the method `encode`'s signature names the dispatched type `T` outside the \
             `#[dispatch]` value, which a trait object does not reveal",
            || expand(method),
        );
    }
}

#[test]
fn rejects_a_trait_without_methods() {
    assert_macro_rejects_with(
        "a trait without methods",
        "`#[derive_dyn_dispatch]` needs at least one method, each with one `#[dispatch]` marker on \
         an argument",
        || {
            expand(quote!(
                type Output;
            ))
        },
    );
}

// The positions of an `impl Trait` and of a generic parameter have their tests in `dyn_desugar`,
// since `#[derive_dyn]` calls the same function.
#[test]
fn rejects_what_a_dyn_compatible_trait_cannot_have() {
    let method = quote!(
        fn encode(&self, #[dispatch] value: &T) -> u8;
    );

    for (items, message) in [
        (
            quote!(const SIZE: usize; #method),
            "`#[derive_dyn_dispatch]` cannot serve a trait with an associated const, which a \
             dyn-compatible trait cannot have",
        ),
        (
            quote!(type Output<'a>; #method),
            "`#[derive_dyn_dispatch]` cannot serve a trait with a generic associated type, which a \
             dyn-compatible trait cannot have",
        ),
        (
            quote!(
                fn encode<W>(&self, #[dispatch] value: &T, out: W);
            ),
            "`#[derive_dyn_dispatch]` cannot serve a method with type or const parameters, which a \
             dyn-compatible method cannot have",
        ),
    ] {
        assert_macro_rejects_with("an item that no dyn trait has", message, || expand(items));
    }
}

#[test]
fn rejects_a_second_attribute() {
    assert_macro_rejects_with(
        "a second derive_dyn_dispatch",
        "`#[derive_dyn_dispatch]` may appear once on a component",
        || {
            expand_with(
                quote!(#[derive_dyn_dispatch] #[derive_dyn_dispatch(AnyValue)]),
                quote!(
                    fn encode(&self, #[dispatch] value: &T) -> u8;
                ),
            )
        },
    );
}

#[test]
fn rejects_the_attribute_on_cgp_getter_and_cgp_type() {
    assert_macro_rejects_with(
        "derive_dyn_dispatch on a #[cgp_getter] trait",
        "`#[derive_dyn_dispatch]` does not apply to a `#[cgp_getter]` trait, whose getters read \
         the context's fields rather than a value behind a pointer",
        || {
            cgp_macro_lib::cgp_getter(
                quote!(),
                quote! {
                    #[derive_dyn_dispatch]
                    pub trait HasName<T> {
                        fn name(#[dispatch] value: &T) -> &str;
                    }
                },
            )
        },
    );

    assert_macro_rejects_with(
        "derive_dyn_dispatch on a #[cgp_type] trait",
        "`#[derive_dyn_dispatch]` needs at least one method, each with one `#[dispatch]` marker on \
         an argument",
        || {
            cgp_macro_lib::cgp_type(
                quote!(),
                quote! {
                    #[derive_dyn_dispatch]
                    pub trait HasNameType {
                        type Name;
                    }
                },
            )
        },
    );
}
