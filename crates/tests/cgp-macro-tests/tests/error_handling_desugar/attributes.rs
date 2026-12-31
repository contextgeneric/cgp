//! An attribute on a magic method moves to the expression that replaces it, and an attribute on
//! another expression stays where it is.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use cgp_macro_core::visitors::QualifiedSelf;
use proc_macro2::TokenStream;
use quote::quote;

use super::expansion::{FORMS, Form, expected, expected_bounds, written};
use super::{block_text, desugar};

/// `body` rewritten under `&self` in a `#[cgp_fn]` function.
fn desugar_body(body: TokenStream) -> (String, Vec<String>) {
    desugar(&QualifiedSelf::SelfType, "&self", body)
}

/// The table's expansion of `form` under `&self` in a `#[cgp_fn]` function.
fn expansion(form: Form) -> TokenStream {
    expected(form, &quote!(Self), true)
}

// Property: for all forms that are a magic call themselves, and the positions of a statement, a
//   tail, and an element, the rewrite of the call under attributes is the attributes in their order
//   and then the expansion that the table gives, with the bounds of the call without attributes.
// Concern: the visitor replaces the call by a new expression, so the attributes were lost, and a
//   call under a `#[cfg]` ran in every configuration.
// Handled: `replace_expr` moves the attributes to the new expression.
#[test]
fn attributes_move_to_the_expansion_of_each_form() {
    let attributes = quote!(#[allow(unused)] #[cfg(feature = "strict")]);

    for form in FORMS {
        if matches!(form, Form::RaiseMacroInExpr) {
            continue;
        }
        let call = written(form);
        let expansion = expansion(form);

        let positions = [
            (
                quote!({ #attributes #call; }),
                quote!({ #attributes #expansion; }),
            ),
            (
                quote!({ #attributes #call }),
                quote!({ #attributes #expansion }),
            ),
            (
                quote!({ [first, #attributes #call] }),
                quote!({ [first, #attributes #expansion] }),
            ),
        ];
        for (body, expected_body) in positions {
            let (actual, bounds) = desugar_body(body.clone());

            assert_eq!(actual, block_text(expected_body), "expansion of `{body}`");
            assert_eq!(bounds, expected_bounds(form, true), "bounds of `{body}`");
        }
    }
}

// Property: for all magic calls inside an expression under an attribute, the attribute stays on
//   that expression, and the expansion of the call gets none.
// Inputs: a call around the magic call, a method after it, and a magic method after it.
#[test]
fn attribute_of_an_outer_expression_stays_on_it() {
    let raised = expansion(Form::RaiseTyped);
    let message = expansion(Form::RaiseMacro);
    let cases = [
        (
            quote!({
                #[cfg(feature = "strict")]
                Err(raise_error!("failed: {}", code));
            }),
            quote!({ #[cfg(feature = "strict")] Err(#message); }),
        ),
        (
            quote!({
                #[cfg(feature = "strict")]
                load().raise_error::<io::Error>().ok();
            }),
            quote!({ #[cfg(feature = "strict")] #raised.ok(); }),
        ),
    ];
    for (body, expected_body) in cases {
        let (actual, _) = desugar_body(body.clone());
        assert_eq!(actual, block_text(expected_body), "expansion of `{body}`");
    }

    let (actual, _) = desugar_body(quote!({
        #[cfg(feature = "strict")]
        load().raise_error::<io::Error>().wrap_error("outer");
    }));
    assert!(
        actual.starts_with("{ # [cfg (feature = \"strict\")] match match load ()"),
        "the attribute stands on the outer `match`: {actual}",
    );
    assert_eq!(actual.matches("cfg").count(), 1, "it stands once: {actual}");
}

// Property: an attribute on a magic method inside another macro's body moves to the expansion.
// Reaches: the body holds a magic name, so the visitor parses it as expressions.
#[test]
fn attribute_inside_a_macro_body_moves_to_the_expansion() {
    let (actual, _) = desugar_body(quote!({
        vec![
            first,
            #[cfg(feature = "strict")]
            load().raise_error::<io::Error>(),
        ]
    }));

    assert!(
        actual.contains("[first , # [cfg (feature = \"strict\")] match load ()"),
        "the attribute stands on the `match`: {actual}",
    );
}
