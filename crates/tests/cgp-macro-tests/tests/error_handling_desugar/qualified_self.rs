//! `ItemCgpImpl::qualified_self` reads the context type `#[handle_error]` names from a
//! `#[cgp_impl]` header. This test checks that choice directly, since the provider rewrite turns an
//! emitted `Self` into the same text, and the integration tests cannot tell the choices apart.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_impl.md.

use cgp_macro_core::types::cgp_impl::ItemCgpImpl;
use cgp_macro_core::visitors::QualifiedSelf;
use syn::{Type, parse_quote, parse_str};

fn qualified_self(args: &str, item_impl: syn::ItemImpl) -> QualifiedSelf {
    ItemCgpImpl {
        args: parse_str(args).unwrap(),
        item_impl,
    }
    .qualified_self()
    .unwrap()
}

fn context(ty: Type) -> QualifiedSelf {
    QualifiedSelf::Type(Box::new(ty))
}

// Property: the postcondition of `qualified_self`, for each header form: the passthrough, a header
// with `for`, and a header without it.
// Concern: an emitted `Self` passes every integration test, since the provider rewrite replaces it
// with the same context type; only the span differs.
// Handled: `qualified_self` returns `QualifiedSelf::Type` for every header but the
// `#[cgp_impl(Self)]` passthrough, with the type after `for` or the `__Context__` that `lower`
// inserts.
#[test]
fn context_type_follows_the_header_form() {
    assert_eq!(
        qualified_self("Self", parse_quote!(impl CanGreet for App {})),
        QualifiedSelf::SelfType,
        "the `#[cgp_impl(Self)]` passthrough keeps `Self`",
    );
    assert_eq!(
        qualified_self(
            "new Greet",
            parse_quote!(
                impl<Context> Greeter for Context {}
            )
        ),
        context(parse_quote!(Context)),
        "a header with `for` names its context",
    );
    assert_eq!(
        qualified_self("new Greet", parse_quote!(impl Greeter for App {})),
        context(parse_quote!(App)),
        "a header with `for` and a concrete context names that type",
    );
    assert_eq!(
        qualified_self("new Greet", parse_quote!(impl Greeter {})),
        context(parse_quote!(__Context__)),
        "a header without `for` names the inserted `__Context__`",
    );
}
