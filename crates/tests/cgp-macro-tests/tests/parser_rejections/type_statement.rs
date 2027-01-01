//! The `type Key = Type;` statement of a wiring table: a path that names no component, the
//! attributes that the table does not support, and the forms that a user of `:` entries or of paths
//! is likely to write in its place.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

/// Asserts that `delegate_components!` rejects a table for `App` with the body `body`.
#[track_caller]
fn check_rejected(body: TokenStream, message: &str) {
    assert_macro_rejects_with(&body.to_string(), message, || {
        cgp_macro_lib::delegate_components(quote!( App { #body } ))
    });
}

// Property: a path without a type is refused, since a bare name in a path is no type, and the
//   guard would have no component to bound.
#[test]
fn rejects_a_path_that_names_no_component() {
    let message =
        "this path names no component; a `type` statement binds the key of an abstract type";

    check_rejected(quote!(type @app.core = T;), message);
    check_rejected(quote!(type @app.{Label, core} = T;), message);
}

// Property: a table that checks nothing refuses a check attribute on a `type` statement, on either
//   side of the keyword, and in a namespace.
// Concern: the attributes in front of `type` join those of the key, and could be read and dropped.
// Handled: the statement puts them in front of the key's own, which the table validates.
#[test]
fn rejects_an_attribute_that_the_table_does_not_support() {
    check_rejected(
        quote!(
            #[skip_check]
            type Label = T;
        ),
        "unsupported attribute: skip_check",
    );
    check_rejected(
        quote!(type #[check_params(u8)] Label = T;),
        "unsupported attribute: check_params",
    );
    assert_macro_rejects_with(
        "cgp_namespace with an attribute on a `type` statement",
        "unsupported attribute: skip_check",
        || {
            cgp_macro_lib::cgp_namespace(quote!(
                new MyNamespace { #[skip_check] type Label = T; }
            ))
        },
    );
}

// Property: a check attribute in front of `type` and another one after it are two attributes on one
//   key, as on an entry.
// Concern: the two lists join, and one of them could replace the other.
// Handled: the statement keeps every attribute of both, and the key then has two.
#[test]
fn rejects_a_check_attribute_on_each_side_of_the_keyword() {
    let message = "Expected at most one `#[check_params]` or `#[skip_check]` attribute";

    for table in [
        quote!(App { #[skip_check] type #[check_params(u8)] Label = T; }),
        quote!(App {
            #[skip_check]
            #[check_params(u8)]
            Label: T
        }),
    ] {
        assert_macro_rejects_with(&table.to_string(), message, || {
            cgp_macro_lib::delegate_and_check_components(table.clone())
        });
    }
}

// Property: an attribute in front of another statement is refused, since `type` alone takes one
//   there. The parser then reads an entry, whose key would be `open`.
#[test]
fn rejects_an_attribute_in_front_of_another_statement() {
    check_rejected(quote!(#[skip_check] open Label;), "expected `:`");
}

// Property: a `type` statement after an entry is refused, as any other statement there.
#[test]
fn rejects_a_type_statement_after_an_entry() {
    check_rejected(
        quote!(FooComponent: Foo, type Label = T;),
        "expected one of: `for`, parentheses, `fn`, `unsafe`, `extern`, identifier, `::`, `<`, \
         `dyn`, square brackets, `*`, `&`, `!`, `impl`, `_`, lifetime",
    );
}

// Property: a statement ends with `;`, and its path begins with `@`.
#[test]
fn rejects_the_punctuation_of_an_entry() {
    check_rejected(quote!(type Label = T,), "expected `;`");
    check_rejected(quote!(type app.Label = T;), "expected `=`");
}
