//! `respan_token_trees` and `override_synthesized_span_deep`, which re-span tokens at every depth
//! of a token stream, as an inline `match` that nests its calls inside groups needs.
//!
//! See cgp-knowledge-base/cgp/implementation/README.md#spans.

use cgp_macro_core::functions::{override_synthesized_span_deep, respan_token_trees};
use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use quote::quote;
use syn::Expr;

/// The inputs, from depth 0 to depth 2, with the label of every token tree in source order, a
/// group before its contents, written from the token streams by hand.
fn cases() -> Vec<(TokenStream, Vec<&'static str>)> {
    vec![
        (quote!(a + 1), vec!["a", "+", "1"]),
        (quote!(f(x, y)), vec!["f", "()", "x", ",", "y"]),
        (quote!({ g([y]) }), vec!["{}", "g", "()", "[]", "y"]),
        (
            quote!(match e {
                Ok(v) => Ok(v),
            }),
            vec![
                "match", "e", "{}", "Ok", "()", "v", "=", ">", "Ok", "()", "v", ",",
            ],
        ),
    ]
}

fn label(tree: &TokenTree) -> String {
    match tree {
        TokenTree::Group(group) => match group.delimiter() {
            Delimiter::Parenthesis => "()".to_owned(),
            Delimiter::Bracket => "[]".to_owned(),
            Delimiter::Brace => "{}".to_owned(),
            Delimiter::None => "none".to_owned(),
        },
        TokenTree::Ident(ident) => ident.to_string(),
        TokenTree::Punct(punct) => punct.as_char().to_string(),
        TokenTree::Literal(literal) => literal.to_string(),
    }
}

/// A named `choose` for `respan_token_trees`.
type Policy = (&'static str, fn(&TokenTree) -> Option<Span>);

/// The `choose` policies the tests run under: none moves a tree, so every group stays as it is;
/// every tree moves; only groups move, so a group is re-spanned while its contents are not; only
/// leaves move, so a group whose contents moved is rebuilt with its own span.
fn policies() -> Vec<Policy> {
    vec![
        ("none", |_| None),
        ("every tree", |_| Some(Span::call_site())),
        ("groups only", |tree| {
            matches!(tree, TokenTree::Group(_)).then(Span::call_site)
        }),
        ("leaves only", |tree| {
            (!matches!(tree, TokenTree::Group(_))).then(Span::call_site)
        }),
    ]
}

// Property: the first postcondition of `respan_token_trees`, for every policy and every case.
#[test]
fn respan_keeps_token_text_under_every_policy() {
    for (policy, choose) in policies() {
        for (tokens, _) in cases() {
            let result = respan_token_trees(tokens.clone(), &mut |tree| choose(tree));
            assert_eq!(
                result.to_string(),
                tokens.to_string(),
                "policy `{policy}` keeps the text of `{tokens}`",
            );
        }
    }
}

// Property: the second postcondition of `respan_token_trees`, for every policy and every case.
// Concern: a recursion that skipped a group's contents, or chose for a group only after its
//   contents, would leave the nested calls of an inline `match` on the macro's call site; one that
//   stopped recursing once a group moved would skip that group's contents.
// Handled: each tree is passed to `choose` before a group's stream is rebuilt from its contents,
//   whatever `choose` returns for the group.
#[test]
fn respan_visits_every_tree_in_order_under_every_policy() {
    for (policy, choose) in policies() {
        for (tokens, expected) in cases() {
            let mut visited = Vec::new();
            respan_token_trees(tokens.clone(), &mut |tree| {
                visited.push(label(tree));
                choose(tree)
            });
            assert_eq!(
                visited, expected,
                "policy `{policy}` visits the trees of `{tokens}` in source order",
            );
        }
    }
}

// Property: the first postcondition of `override_synthesized_span_deep`, through a re-parse as an
//   expression.
#[test]
fn deep_override_keeps_expression_text() {
    for (tokens, _) in cases() {
        let expr: Expr = syn::parse2(tokens.clone()).unwrap();
        let respanned = override_synthesized_span_deep(Span::call_site(), &expr).unwrap();
        assert_eq!(
            quote!(#respanned).to_string(),
            quote!(#expr).to_string(),
            "re-spanning keeps `{tokens}`",
        );
    }
}
