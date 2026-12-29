//! `#[handle_log]` on `#[cgp_fn]` and `#[cgp_impl]` rejects the magic macro calls it cannot
//! rewrite, each with a message on the offending token: a malformed call, which the parser's own
//! tests in `log_handling_desugar` cover form by form, and a magic macro inside a macro body that
//! does not parse as expressions. It reports every rejection in a body and in every method of a
//! provider, and rejects a second `#[handle_log]` and one with arguments. The trait macros,
//! `#[cgp_component]`, `#[cgp_type]`, `#[cgp_getter]`, and `#[cgp_auto_getter]`, reject the
//! attribute, since a trait definition lacks a body to rewrite.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_log.md (Tests), and
//! cgp-knowledge-base/cgp/reference/attributes/handle_log.md for the user-facing rules.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// `#[cgp_fn]` on a `#[handle_log]` function with a `&self` receiver and `body`.
fn handle_log_fn(body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_fn(
        quote!(),
        quote! {
            #[handle_log]
            pub fn run(&self) #body
        },
    )
}

const MISSING_EQUALS: &str = "expected `=` after the field key `user_id`; write `user_id = user_id`, `%user_id`, or `?user_id`";

// Property: for all bodies with a malformed magic macro call, `#[cgp_fn]` rejects the function
// with the parser's message.
#[test]
fn rejects_malformed_call() {
    assert_macro_rejects_with("a field without `=`", MISSING_EQUALS, || {
        handle_log_fn(quote!({
            log_info!(user_id id; "m");
        }))
    });
}

// Property: for all bodies with a magic macro inside a macro body that does not parse as
// expressions, `#[cgp_fn]` rejects the function with the message this test pins.
#[test]
fn rejects_magic_macro_in_unparsable_macro_body() {
    assert_macro_rejects_with(
        "a magic macro inside `vec![_; n]`",
        "`#[handle_log]` cannot rewrite a magic macro inside this macro, whose body is not a list \
         of expressions; move the log call outside the macro",
        || {
            handle_log_fn(quote!({
                let calls = vec![log_info!("m"); 2];
            }))
        },
    );
}

// Property: the rejection postconditions of `desugar_log_handlers` and `desugar_impl_items`: a
// function and a provider report the rejections of every call and every method, in order.
// Concern: a lowering that returned at the first rejection would hide the later ones until the
// first was fixed.
// Handled: `push_error` combines each rejection with the earlier ones, and `desugar_impl_items`
// desugars every method.
#[test]
fn reports_every_rejection() {
    let empty_message = "`log_warn!` needs a message: a format string and its arguments";

    let error = handle_log_fn(quote!({
        log_info!(user_id id; "m");
        log_warn!();
    }))
    .expect_err("both calls are rejected");
    let messages: Vec<String> = error.into_iter().map(|error| error.to_string()).collect();
    assert_eq!(
        messages,
        vec![MISSING_EQUALS.to_owned(), empty_message.to_owned()]
    );

    let error = cgp_macro_lib::cgp_impl(
        quote!(new Run),
        quote! {
            #[handle_log]
            impl Runner {
                fn run(&self) {
                    log_info!(user_id id; "m");
                }

                fn rerun() {
                    log_warn!();
                }
            }
        },
    )
    .expect_err("both methods are rejected");
    let messages: Vec<String> = error.into_iter().map(|error| error.to_string()).collect();
    assert_eq!(
        messages,
        vec![MISSING_EQUALS.to_owned(), empty_message.to_owned()]
    );
}

// Property: a function or a provider carrying `#[handle_log]` twice, or `#[handle_log]` with
// arguments, is rejected with the message this test pins.
#[test]
fn rejects_repeated_attribute_and_arguments() {
    let twice = "handle_log attribute can only be defined once";
    let arguments = "`#[handle_log]` takes no arguments; the magic macros name their own levels";

    assert_macro_rejects_with("#[handle_log] twice on cgp_fn", twice, || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote! {
                #[handle_log]
                #[handle_log]
                pub fn run(&self) {}
            },
        )
    });
    assert_macro_rejects_with("#[handle_log] twice on cgp_impl", twice, || {
        cgp_macro_lib::cgp_impl(
            quote!(new Run),
            quote! {
                #[handle_log]
                #[handle_log]
                impl Runner {
                    fn run(&self) {}
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_log(...)] on cgp_fn", arguments, || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote! {
                #[handle_log(info)]
                pub fn run(&self) {}
            },
        )
    });
}

const ON_TRAIT: &str = "`#[handle_log]` rewrites the body of a `#[cgp_fn]` function, a `#[cgp_impl]` provider, or a `#[cgp_module]` module, not a trait definition";

// Property: for all trait macros, `#[cgp_component]`, `#[cgp_type]`, `#[cgp_getter]`, and
// `#[cgp_auto_getter]`, a trait carrying `#[handle_log]` is rejected with the message this test
// pins.
#[test]
fn rejects_handle_log_on_trait_macros() {
    assert_macro_rejects_with("#[handle_log] on cgp_component", ON_TRAIT, || {
        cgp_macro_lib::cgp_component(
            quote!(Loader),
            quote! {
                #[handle_log]
                pub trait CanLoad {
                    fn load(&self) -> u32;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_log] on cgp_type", ON_TRAIT, || {
        cgp_macro_lib::cgp_type(
            quote!(),
            quote! {
                #[handle_log]
                pub trait HasNameType {
                    type Name;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_log] on cgp_getter", ON_TRAIT, || {
        cgp_macro_lib::cgp_getter(
            quote!(),
            quote! {
                #[handle_log]
                pub trait HasName {
                    fn name(&self) -> &str;
                }
            },
        )
    });
    assert_macro_rejects_with("#[handle_log] on cgp_auto_getter", ON_TRAIT, || {
        cgp_macro_lib::cgp_auto_getter(
            quote!(),
            quote! {
                #[handle_log]
                pub trait HasName {
                    fn name(&self) -> &str;
                }
            },
        )
    });
}
