//! `#[derive_dyn]` on a `#[cgp_component]` trait rejects, with a message on the item, every form
//! that its first version does not support: a method without a `&self` receiver, a method with a
//! type or const parameter, an `impl Trait` argument or return type, `impl Future` with a message
//! that names `async fn`, an associated const, a generic associated type, a second
//! `#[derive_dyn]` on one component, a malformed attribute, and the attribute on a `#[cgp_type]`
//! or `#[cgp_getter]` trait. A component of the supported forms expands, without the attribute
//! in its output.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md (Tests) for these
//! failure cases, and cgp-knowledge-base/cgp/reference/attributes/derive_dyn.md for the
//! user-facing semantics.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// Expands `#[cgp_component(Notifier)]` on a `#[derive_dyn]` trait `CanNotify` with `items`.
fn expand_dyn_component(items: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_component(
        quote!(Notifier),
        quote! {
            #[derive_dyn]
            pub trait CanNotify {
                #items
            }
        },
    )
}

#[test]
fn rejects_a_method_without_a_receiver() {
    assert_macro_rejects_with(
        "derive_dyn on a method without a receiver",
        "`#[derive_dyn]` needs a `&self` receiver on each method, since `UseDyn` reads the dyn \
         value from the context",
        || {
            expand_dyn_component(quote!(
                fn notify(message: &str);
            ))
        },
    );
}

#[test]
fn rejects_a_receiver_other_than_ref_self() {
    for receiver in [quote!(&mut self), quote!(self), quote!(self: Box<Self>)] {
        assert_macro_rejects_with(
            "derive_dyn on a method whose receiver is not `&self`",
            "`#[derive_dyn]` accepts only methods with a `&self` receiver",
            || expand_dyn_component(quote!(fn notify(#receiver, message: &str);)),
        );
    }
}

#[test]
fn rejects_a_type_or_const_parameter() {
    for method in [
        quote!(
            fn notify<T>(&self, message: T);
        ),
        quote!(
            fn notify<const N: usize>(&self, message: [u8; N]);
        ),
    ] {
        assert_macro_rejects_with(
            "derive_dyn on a method with a type or const parameter",
            "`#[derive_dyn]` cannot serve a method with type or const parameters, which a \
             dyn-compatible method cannot have",
            || expand_dyn_component(method.clone()),
        );
    }
}

#[test]
fn rejects_an_impl_trait_argument() {
    assert_macro_rejects_with(
        "derive_dyn on a method with an `impl Trait` argument",
        "`#[derive_dyn]` cannot serve a method with an `impl Trait` argument, which is a type \
         parameter that a dyn-compatible method cannot have",
        || {
            expand_dyn_component(quote!(
                fn notify(&self, message: impl AsRef<str>);
            ))
        },
    );
}

#[test]
fn rejects_an_impl_trait_return() {
    assert_macro_rejects_with(
        "derive_dyn on a method that returns `impl Trait`",
        "`#[derive_dyn]` cannot serve a method that returns `impl Trait`, which a dyn-compatible \
         method cannot return",
        || {
            expand_dyn_component(quote!(
                fn recipients(&self) -> impl Iterator<Item = String>;
            ))
        },
    );
}

/// `impl Future` is rejected like any other return-position `impl Trait`, and the message names the
/// forms that pass: an `async fn` under `#[async_trait]` placed below `#[cgp_component]`, or the
/// `async-trait` crate.
#[test]
fn rejects_an_impl_future_return_naming_async_fn() {
    assert_macro_rejects_with(
        "derive_dyn on a method that returns `impl Future`",
        "`#[derive_dyn]` cannot serve a method that returns `impl Future`; write an `async fn`, \
         and place `#[async_trait]` below `#[cgp_component]` or use the `async-trait` crate",
        || {
            expand_dyn_component(quote!(
                fn notify(&self, message: &str) -> impl core::future::Future<Output = ()>;
            ))
        },
    );
}

#[test]
fn rejects_an_associated_const() {
    assert_macro_rejects_with(
        "derive_dyn on a trait with an associated const",
        "`#[derive_dyn]` cannot serve a trait with an associated const, which a dyn-compatible \
         trait cannot have",
        || {
            expand_dyn_component(quote! {
                const LIMIT: usize;
                fn notify(&self, message: &str);
            })
        },
    );
}

#[test]
fn rejects_a_generic_associated_type() {
    assert_macro_rejects_with(
        "derive_dyn on a trait with a generic associated type",
        "`#[derive_dyn]` cannot serve a trait with a generic associated type, which a \
         dyn-compatible trait cannot have",
        || {
            expand_dyn_component(quote! {
                type Receipt<'a>;
                fn notify(&self, message: &str);
            })
        },
    );
}

#[test]
fn rejects_a_repeated_attribute() {
    assert_macro_rejects_with(
        "derive_dyn twice on one component",
        "`#[derive_dyn]` may appear once on a component",
        || {
            cgp_macro_lib::cgp_component(
                quote!(Notifier),
                quote! {
                    #[derive_dyn]
                    #[derive_dyn(NotifierObject)]
                    pub trait CanNotify {
                        fn notify(&self, message: &str);
                    }
                },
            )
        },
    );
}

/// The attribute takes at most one identifier in parentheses, so trailing tokens and the name-value
/// form are rejected while it is parsed; the messages are syn's, which `parse_args_with` gives for
/// leftover tokens and for an attribute without parentheses.
#[test]
fn rejects_a_malformed_attribute() {
    for (attribute, message) in [
        (
            quote!(#[derive_dyn(NotifierObject, Extra)]),
            "unexpected token",
        ),
        (
            quote!(#[derive_dyn = "NotifierObject"]),
            "expected parentheses: #[derive_dyn(...)]",
        ),
    ] {
        assert_macro_rejects_with(&attribute.to_string(), message, || {
            cgp_macro_lib::cgp_component(
                quote!(Notifier),
                quote! {
                    #attribute
                    pub trait CanNotify {
                        fn notify(&self, message: &str);
                    }
                },
            )
        });
    }
}

/// A component of every form the first version supports expands, so the rejections above fail for
/// their own reason, and the expansion no longer carries `#[derive_dyn]`, which rustc would report
/// as an unknown attribute.
#[test]
fn accepts_the_supported_forms_and_consumes_the_attribute() {
    let tokens = expand_dyn_component(quote! {
        type Receipt;
        fn notify(&self, recipient: &str, message: &str) -> Self::Receipt;
        fn label<'a>(&'a self, prefix: &'a str) -> &'a str;
        async fn flush(&self);
    })
    .unwrap_or_else(|error| panic!("the supported forms are rejected: {error}"));

    assert!(
        !tokens.to_string().contains("derive_dyn"),
        "the expansion leaves `#[derive_dyn]` in place:\n{tokens}"
    );
}

#[test]
fn rejects_the_attribute_on_cgp_type() {
    assert_macro_rejects_with(
        "derive_dyn on a #[cgp_type] trait",
        "`#[derive_dyn]` does not apply to a `#[cgp_type]` trait, which declares an abstract type \
         and no method to call through a dyn value",
        || {
            cgp_macro_lib::cgp_type(
                quote!(),
                quote! {
                    #[derive_dyn]
                    pub trait HasNameType {
                        type Name;
                    }
                },
            )
        },
    );
}

#[test]
fn rejects_the_attribute_on_cgp_getter() {
    assert_macro_rejects_with(
        "derive_dyn on a #[cgp_getter] trait",
        "`#[derive_dyn]` does not apply to a `#[cgp_getter]` trait, whose getters read the \
         context's fields, so a dyn value would have nothing to choose",
        || {
            cgp_macro_lib::cgp_getter(
                quote!(),
                quote! {
                    #[derive_dyn]
                    pub trait HasName {
                        fn name(&self) -> &str;
                    }
                },
            )
        },
    );
}
