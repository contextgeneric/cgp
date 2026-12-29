//! `#[handle_error]` on `#[cgp_fn]` rejects the magic-method calls it cannot rewrite, each with a
//! message on the offending token, before `format_args!` or the `where` clause reports a less
//! direct error: a message passed to `.raise_error()`, a turbofish that is empty, holds two
//! arguments, a lifetime, or `_`, a turbofish on `.wrap_error()`, a missing message or one that
//! does not start with a string literal, a magic method inside a macro body that does not parse as
//! expressions, and a second `#[handle_error]` on a function or a provider. Every rejection in a
//! body, and in every method of a provider, is reported. The trait macros, `#[cgp_component]`,
//! `#[cgp_type]`, `#[cgp_getter]`, and `#[cgp_auto_getter]`, reject the attribute, since a trait
//! definition lacks a body to rewrite.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md (Tests), and
//! cgp-knowledge-base/cgp/reference/attributes/handle_error.md for the user-facing rules.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// `#[cgp_fn]` on a `#[handle_error]` function with a `&self` receiver and `body`.
fn handle_error_fn(body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_fn(
        quote!(),
        quote! {
            #[handle_error]
            pub fn run(&self) -> Result<(), Error> #body
        },
    )
}

// Property: for all bodies with a message passed to `.raise_error()`, `#[cgp_fn]` rejects the
// function, as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_message_on_raise_error() {
    assert_macro_rejects_with(
        "a message passed to .raise_error()",
        "`.raise_error()` takes no message; use `.raise_and_wrap_error(\"…\")` to add one",
        || handle_error_fn(quote!({ load().raise_error("failed") })),
    );
}

// Property: for all bodies with an empty turbofish, `#[cgp_fn]` rejects the function, as the
// reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_empty_turbofish() {
    // Written as a string, since rustfmt drops an empty turbofish inside `quote!`.
    let body: TokenStream = "{ load().raise_error::<>() }".parse().unwrap();
    assert_macro_rejects_with(
        "an empty turbofish",
        "expected one source error type in the turbofish",
        || handle_error_fn(body),
    );
}

// Property: for all bodies with a turbofish of two types, `#[cgp_fn]` rejects the function, as the
// reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_two_type_arguments() {
    assert_macro_rejects_with(
        "two type arguments",
        "expected one source error type in the turbofish, found more",
        || handle_error_fn(quote!({ load().raise_error::<A, B>() })),
    );
}

// Property: for all bodies with a turbofish holding a lifetime, `#[cgp_fn]` rejects the function,
// as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_lifetime_argument() {
    assert_macro_rejects_with(
        "a lifetime argument",
        "expected a source error type in the turbofish",
        || handle_error_fn(quote!({ load().raise_and_wrap_error::<'a>("failed") })),
    );
}

// Concern: an earlier draft of the visitor copied `_` into the `where` clause, where it fails with
// `E0121`.
// Handled: `source_type` rejects a `_` type argument before any bound is built.
// Property: for all bodies with a `_` turbofish, `#[cgp_fn]` rejects the function, as the
// reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_inferred_source_type() {
    assert_macro_rejects_with(
        "a `_` source type",
        "the source error type cannot be `_`, since it becomes a `where` bound; name the type, or \
         omit the turbofish and list the type in `#[handle_error(...)]`",
        || handle_error_fn(quote!({ load().raise_error::<_>() })),
    );
}

// Property: for all bodies with a turbofish on `.wrap_error()`, `#[cgp_fn]` rejects the function,
// as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_turbofish_on_wrap_error() {
    assert_macro_rejects_with(
        "a turbofish on .wrap_error()",
        "`.wrap_error()` takes no type argument; use `.raise_and_wrap_error::<E>(\"…\")` to raise \
         a source error first",
        || handle_error_fn(quote!({ load().wrap_error::<A>("failed") })),
    );
}

// Property: for all bodies with a missing message, on each form that takes one, `#[cgp_fn]` rejects
// the function, as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_missing_message() {
    assert_macro_rejects_with(
        "`.wrap_error()` without a message",
        "`.wrap_error()` needs a message: a format string and its arguments",
        || handle_error_fn(quote!({ load().wrap_error() })),
    );
    assert_macro_rejects_with(
        "`raise_error!()` without a message",
        "`raise_error!` needs a message: a format string and its arguments",
        || handle_error_fn(quote!({ Err(raise_error!()) })),
    );
}

// Property: for all bodies with a message that does not start with a string literal, `#[cgp_fn]`
// rejects the function, as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_non_literal_message() {
    assert_macro_rejects_with(
        "a message that is not a string literal",
        "`.raise_and_wrap_error()` expects its message to start with a string literal",
        || handle_error_fn(quote!({ load().raise_and_wrap_error::<A>(message) })),
    );
}

// Property: for all bodies whose `raise_error!` does not parse as comma-separated expressions,
// `#[cgp_fn]` rejects the function, as the reference's *Syntax* documents, with the message this
// test pins.
// Concern: such a body otherwise reached `format_args!`, which reports it on the macro's call site.
// Handled: `desugar_raise_macro` parses the body as comma-separated expressions and rejects it,
// on the macro's delimiters, when that fails.
#[test]
fn rejects_unparsable_raise_error_body() {
    assert_macro_rejects_with(
        "a `raise_error!` body that does not parse",
        "`raise_error!` takes a format string and its arguments, as `format!` does",
        || handle_error_fn(quote!({ Err(raise_error!("failed"; 1)) })),
    );
}

// Concern: an earlier draft of the visitor did not rewrite inside a macro call, and left the magic
// method as a call to a method that does not exist (`E0599`); a body that does not parse as
// expressions still cannot be rewritten, so it is rejected on the magic method's name.
// Handled: `visit_macro_mut` rejects such a body on the first magic name `find_magic_name` finds.
// Property: for all bodies with a magic method in a macro body that does not parse as expressions,
// `#[cgp_fn]` rejects the function, as the reference's *Syntax* documents, with the message this
// test pins.
#[test]
fn rejects_magic_method_in_unparsable_macro_body() {
    assert_macro_rejects_with(
        "a magic method in a macro body that does not parse",
        "`#[handle_error]` cannot rewrite a magic method inside this macro, whose body is not a \
         list of expressions; bind the result to a variable outside the macro first",
        || handle_error_fn(quote!({ Ok(vec![load().raise_error::<A>(); 2]) })),
    );
}

// Property: for all items with a second `#[handle_error]`, `#[cgp_fn]` and `#[cgp_impl]` reject
// the item, as the reference's *Syntax* documents, with the message this test pins.
#[test]
fn rejects_second_handle_error() {
    assert_macro_rejects_with(
        "two #[handle_error] attributes",
        "handle_error attribute can only be defined once",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote! {
                    #[handle_error]
                    #[handle_error(String)]
                    pub fn run(&self) -> Result<(), Error> { Ok(()) }
                },
            )
        },
    );
    assert_macro_rejects_with(
        "two #[handle_error] attributes on a provider",
        "handle_error attribute can only be defined once",
        || {
            cgp_macro_lib::cgp_impl(
                quote!(new Run),
                quote! {
                    #[handle_error]
                    #[handle_error(String)]
                    impl Runner {
                        fn run(&self) -> Result<(), Error> { Ok(()) }
                    }
                },
            )
        },
    );
}

// Property: the third postcondition of `desugar_error_handlers`: every rejection in the body is
// reported.
// Concern: an earlier draft of the visitor kept only the last error and continued after one.
// Handled: `push_error` combines each rejection with the earlier ones, and the visitor keeps
// walking.
#[test]
fn reports_every_rejection() {
    let error = handle_error_fn(quote!({
        load().raise_error("first")?;
        load().wrap_error::<A>("second")
    }))
    .expect_err("both calls are rejected");

    let messages: Vec<String> = error.into_iter().map(|error| error.to_string()).collect();
    assert_eq!(
        messages,
        vec![
            "`.raise_error()` takes no message; use `.raise_and_wrap_error(\"…\")` to add one"
                .to_owned(),
            "`.wrap_error()` takes no type argument; use `.raise_and_wrap_error::<E>(\"…\")` to \
             raise a source error first"
                .to_owned(),
        ],
    );
}

// Property: the rejection postcondition of `desugar_impl_items`: a `#[cgp_impl]` block reports the
// rejections of every method, in the methods' order.
// Concern: the provider lowering returned at the first method with a rejection, so a second
// method's malformed call was reported only after the first was fixed.
// Handled: `desugar_impl_items` combines each method's rejections with the earlier ones and
// desugars the remaining methods.
#[test]
fn reports_every_rejection_across_provider_methods() {
    let error = cgp_macro_lib::cgp_impl(
        quote!(new Run),
        quote! {
            #[handle_error]
            impl Runner {
                fn run(&self) -> Result<(), Error> {
                    load().raise_error("first")
                }

                fn rerun(&self) -> Result<(), Error> {
                    load().wrap_error::<A>("second")
                }
            }
        },
    )
    .expect_err("both methods are rejected");

    let messages: Vec<String> = error.into_iter().map(|error| error.to_string()).collect();
    assert_eq!(
        messages,
        vec![
            "`.raise_error()` takes no message; use `.raise_and_wrap_error(\"…\")` to add one"
                .to_owned(),
            "`.wrap_error()` takes no type argument; use `.raise_and_wrap_error::<E>(\"…\")` to \
             raise a source error first"
                .to_owned(),
        ],
    );
}

const ON_TRAIT: &str = "`#[handle_error]` rewrites the body of a `#[cgp_fn]` function, a `#[cgp_impl]` provider, or a `#[cgp_module]` module, not a trait definition";

// Property: for all trait macros, `#[cgp_component]`, `#[cgp_type]`, `#[cgp_getter]`, and
// `#[cgp_auto_getter]`, a trait carrying `#[handle_error]` is rejected, as the reference documents,
// with the message this test pins.
// Concern: the trait macros passed the attribute through, so the compiler reported only that it
// does not know the attribute.
// Handled: `CgpComponentAttributes`, which the trait macros parse their attributes with, rejects
// `#[handle_error]` with a spanned error.
#[test]
fn rejects_handle_error_on_trait_macros() {
    assert_macro_rejects_with("#[handle_error] on cgp_component", ON_TRAIT, || {
        cgp_macro_lib::cgp_component(
            quote!(Loader),
            quote! {
                #[handle_error]
                pub trait CanLoad {
                    fn load(&self) -> u32;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_error] on cgp_type", ON_TRAIT, || {
        cgp_macro_lib::cgp_type(
            quote!(),
            quote! {
                #[handle_error]
                pub trait HasNameType {
                    type Name;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_error] on cgp_getter", ON_TRAIT, || {
        cgp_macro_lib::cgp_getter(
            quote!(),
            quote! {
                #[handle_error]
                pub trait HasName {
                    fn name(&self) -> &str;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_error] on cgp_auto_getter", ON_TRAIT, || {
        cgp_macro_lib::cgp_auto_getter(
            quote!(),
            quote! {
                #[handle_error]
                pub trait HasName {
                    fn name(&self) -> &str;
                }
            },
        )
    });
}
