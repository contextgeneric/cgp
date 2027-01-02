//! `#[derive_dispatch]` on a `#[cgp_component]` trait rejects, with a spanned message, every trait
//! shape that `UseDispatch` cannot implement: a trait without methods, an associated const, a
//! method with no `#[dispatch]` marker or with two, a marker or attribute with arguments, a
//! second `#[derive_dispatch]`, a marked argument of another type, a typed receiver, methods that
//! dispatch on different types, the dispatched type elsewhere in a signature or an associated
//! type's bounds, a supertrait type projected on `Self` by hand under receiver dispatch, a stray
//! `#[dispatch]` without an attribute that reads it, and the attribute on a `#[cgp_getter]` or
//! `#[cgp_type]` trait.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md for the shapes it accepts
//! and rejects.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// Expands `#[cgp_component(Encoder)]` on a `#[derive_dispatch]` trait `CanEncode<T, U>` with
/// `items`.
fn expand_dispatch_component(items: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_component(
        quote!(Encoder),
        quote! {
            #[derive_dispatch]
            pub trait CanEncode<T, U> {
                #items
            }
        },
    )
}

/// Expands `#[cgp_component(AreaCalculator)]` on a `#[derive_dispatch]` trait `HasArea` with
/// `items`, whose methods dispatch on the receiver.
fn expand_receiver_component(items: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_component(
        quote!(AreaCalculator),
        quote! {
            #[derive_dispatch]
            pub trait HasArea {
                #items
            }
        },
    )
}

const OUTSIDE_T: &str = "names the dispatched type `T` outside the `#[dispatch]` value, which a \
                         variant's payload could not satisfy";

#[test]
fn rejects_a_trait_without_methods() {
    assert_macro_rejects_with(
        "derive_dispatch on a trait without methods",
        "`#[derive_dispatch]` needs at least one method, each with one `#[dispatch]` marker on its \
         receiver or on one argument",
        || {
            expand_dispatch_component(quote!(
                type Output;
            ))
        },
    );
}

#[test]
fn rejects_an_associated_const() {
    assert_macro_rejects_with(
        "derive_dispatch with an associated const",
        "`#[derive_dispatch]` cannot serve a trait with an associated const, since nothing makes \
         the variants agree on its value",
        || {
            expand_dispatch_component(quote! {
                const SIZE: usize;
                fn encode(&self, #[dispatch] value: &T) -> u8;
            })
        },
    );
}

#[test]
fn rejects_a_method_without_a_marker() {
    assert_macro_rejects_with(
        "derive_dispatch on a method without a marker",
        "the method `size` of a `#[derive_dispatch]` trait needs one `#[dispatch]` marker on its \
         receiver or on one argument",
        || {
            expand_dispatch_component(quote! {
                fn encode(&self, #[dispatch] value: &T) -> u8;
                fn size(&self, value: &T) -> usize;
            })
        },
    );
}

#[test]
fn rejects_two_markers_in_one_method() {
    for method in [
        quote!(
            fn encode(&self, #[dispatch] value: &T, #[dispatch] other: &T) -> u8;
        ),
        quote!(
            fn encode(
                &self,
                #[dispatch]
                #[dispatch]
                value: &T,
            ) -> u8;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch on a method with two markers",
            "the method `encode` has more than one `#[dispatch]` marker; mark exactly one receiver \
             or argument",
            || expand_dispatch_component(method),
        );
    }
}

#[test]
fn rejects_arguments_on_the_marker_or_the_attribute() {
    assert_macro_rejects_with(
        "derive_dispatch with a marker that takes arguments",
        "`#[dispatch]` takes no arguments",
        || {
            expand_dispatch_component(quote!(
                fn encode(&self, #[dispatch(T)] value: &T) -> u8;
            ))
        },
    );

    assert_macro_rejects_with(
        "derive_dispatch with arguments",
        "`#[derive_dispatch]` takes no arguments; mark the dispatched argument or receiver of each \
         method with `#[dispatch]`",
        || {
            cgp_macro_lib::cgp_component(
                quote!(Encoder),
                quote! {
                    #[derive_dispatch(T)]
                    pub trait CanEncode<T> {
                        fn encode(&self, #[dispatch] value: &T) -> u8;
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_a_second_attribute() {
    assert_macro_rejects_with(
        "a second derive_dispatch",
        "`#[derive_dispatch]` may appear once on a component",
        || {
            cgp_macro_lib::cgp_component(
                quote!(Encoder),
                quote! {
                    #[derive_dispatch]
                    #[derive_dispatch]
                    pub trait CanEncode<T> {
                        fn encode(&self, #[dispatch] value: &T) -> u8;
                    }
                },
            )
        },
    );
}

// Concern: a method's own type parameter could shadow the trait's `T`, so a marked `value: T`
// would name the method's parameter, which `UseDispatch` cannot dispatch on.
// Handled: `extract_dispatch` leaves out the method's own type parameters when it matches the
// marked type.
#[test]
fn rejects_a_marked_argument_of_another_type() {
    for method in [
        quote!(
            fn encode(&self, #[dispatch] value: u8) -> u8;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: Vec<T>) -> u8;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: &&T) -> u8;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: Box<T>) -> u8;
        ),
        quote!(
            fn encode<T>(&self, #[dispatch] value: T) -> u8;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch on an argument of another type",
            "a `#[dispatch]` argument must have the type `P`, `&P`, or `&mut P` for a type \
             parameter `P` of the trait",
            || expand_dispatch_component(method),
        );
    }
}

#[test]
fn rejects_a_typed_receiver() {
    for method in [
        quote!(
            fn area(#[dispatch] self: Box<Self>) -> f64;
        ),
        quote!(
            fn area(self: &Self) -> f64;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch on a method with a typed receiver",
            "`#[derive_dispatch]` accepts only the receivers `self`, `&self`, and `&mut self`, not \
             a typed receiver such as `self: Box<Self>`",
            || expand_receiver_component(method),
        );
    }
}

#[test]
fn rejects_methods_that_dispatch_on_different_types() {
    for second in [
        quote!(
            fn size(#[dispatch] &self) -> usize;
        ),
        quote!(
            fn size(&self, #[dispatch] value: &U) -> usize;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch on methods that dispatch on different types",
            "every method of a `#[derive_dispatch]` trait must dispatch on the same type: mark the \
             receiver in every method, or an argument of the same type parameter in every method",
            || {
                expand_dispatch_component(quote! {
                    fn encode(&self, #[dispatch] value: &T) -> u8;
                    #second
                })
            },
        );
    }
}

#[test]
fn rejects_the_dispatched_type_elsewhere_in_a_method() {
    for method in [
        quote!(
            fn encode(&self, #[dispatch] value: &T) -> T;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: &T) -> Option<T::Item>;
        ),
        quote!(
            fn encode(&self, #[dispatch] value: &T, other: &T) -> u8;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch with T elsewhere in a signature",
            &format!("the method `encode`'s signature {OUTSIDE_T}"),
            || expand_dispatch_component(method),
        );
    }

    for method in [
        quote!(
            fn encode<V: Into<T>>(&self, #[dispatch] value: &T, other: V) -> u8;
        ),
        quote!(
            fn encode<V>(&self, #[dispatch] value: &T, other: V) -> u8
            where
                T: Into<V>;
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch with T in a method's bounds",
            &format!("the method `encode`'s bounds {OUTSIDE_T}"),
            || expand_dispatch_component(method),
        );
    }
}

#[test]
fn rejects_the_dispatched_type_in_an_associated_type_bound() {
    assert_macro_rejects_with(
        "derive_dispatch with T in an associated type's bounds",
        &format!("an associated type's bounds {OUTSIDE_T}"),
        || {
            expand_dispatch_component(quote! {
                type Output: From<T>;
                fn encode(&self, #[dispatch] value: &T) -> Self::Output;
            })
        },
    );
}

#[test]
fn rejects_self_elsewhere_under_receiver_dispatch() {
    for (method, name) in [
        (
            quote!(
                fn merge(#[dispatch] &self, other: &Self) -> f64;
            ),
            "merge",
        ),
        (
            quote!(
                fn double(#[dispatch] &self) -> Self;
            ),
            "double",
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dispatch with Self elsewhere under receiver dispatch",
            &format!(
                "the method `{name}`'s signature names the dispatched type `Self` outside the \
                 `#[dispatch]` value, which a variant's payload could not satisfy"
            ),
            || expand_receiver_component(method),
        );
    }
}

#[test]
fn rejects_a_hand_written_supertrait_type_under_receiver_dispatch() {
    for return_type in [quote!(Self::Error), quote!(<Self as HasErrorType>::Error)] {
        assert_macro_rejects_with(
            "derive_dispatch with Self::Error written by hand",
            "the method `area`'s signature projects a supertrait's associated type on `Self` by \
             hand; import it with `#[use_type]`, so `#[derive_dispatch]` can require each payload \
             to share it",
            || {
                expand_receiver_component(quote!(
                    fn area(#[dispatch] &self) -> Result<f64, #return_type>;
                ))
            },
        );
    }
}

#[test]
fn rejects_a_marker_without_the_attribute() {
    assert_macro_rejects_with(
        "dispatch without derive_dispatch",
        "`#[dispatch]` marks the dispatched value of a `#[derive_dispatch]` or \
         `#[derive_dyn_dispatch]` component; add one of them to the trait",
        || {
            cgp_macro_lib::cgp_component(
                quote!(Encoder),
                quote! {
                    pub trait CanEncode<T> {
                        fn encode(&self, #[dispatch] value: &T) -> u8;
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_the_attribute_on_cgp_getter_and_cgp_type() {
    assert_macro_rejects_with(
        "derive_dispatch on a #[cgp_getter] trait",
        "`#[derive_dispatch]` does not apply to a `#[cgp_getter]` trait, whose getters read the \
         context's fields rather than a variant's payload",
        || {
            cgp_macro_lib::cgp_getter(
                quote!(),
                quote! {
                    #[derive_dispatch]
                    pub trait HasName {
                        fn name(#[dispatch] &self) -> &str;
                    }
                },
            )
        },
    );

    assert_macro_rejects_with(
        "derive_dispatch on a #[cgp_type] trait",
        "`#[derive_dispatch]` needs at least one method, each with one `#[dispatch]` marker on its \
         receiver or on one argument",
        || {
            cgp_macro_lib::cgp_type(
                quote!(),
                quote! {
                    #[derive_dispatch]
                    pub trait HasNameType {
                        type Name;
                    }
                },
            )
        },
    );
}
