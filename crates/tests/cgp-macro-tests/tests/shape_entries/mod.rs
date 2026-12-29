//! The entries of a shape, the payload that they form, and the patterns that a conversion binds.

use std::collections::BTreeSet;

use cgp_macro_core::types::shape::{Entry, Payload, field_entries};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::Parser;
use syn::visit::Visit;
use syn::{Fields, ItemStruct, Pat, parse_quote};

/// One list of fields for each form and each count that a rule tells apart.
fn field_lists() -> Vec<Fields> {
    [
        parse_quote!(
            struct Unit;
        ),
        parse_quote!(
            struct EmptyNamed {}
        ),
        parse_quote!(
            struct EmptyTuple();
        ),
        parse_quote!(
            struct OneNamed {
                a: u8,
            }
        ),
        parse_quote!(
            struct OneTuple(u8);
        ),
        parse_quote!(
            struct TwoNamed {
                a: u8,
                r#type: u16,
            }
        ),
        parse_quote!(
            struct TwoTuple(u8, u16);
        ),
    ]
    .into_iter()
    .map(|item: ItemStruct| item.fields)
    .collect()
}

fn text(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string()
}

/// The names that a pattern binds, in their order.
fn bound_names(pattern: TokenStream) -> Vec<String> {
    struct Names(Vec<String>);

    impl Visit<'_> for Names {
        fn visit_pat_ident(&mut self, pattern: &syn::PatIdent) {
            self.0.push(pattern.ident.to_string());
        }
    }

    let mut names = Names(Vec::new());
    names.visit_pat(&Pat::parse_single.parse2(pattern).unwrap());
    names.0
}

// Property: for all fields, the entries stand in the order of the declaration, with the types of
// the fields, and no two share a tag, a member, or a binding.
#[test]
fn entries_follow_the_declaration() {
    for fields in field_lists() {
        let entries = field_entries(&fields);

        assert_eq!(
            entries
                .iter()
                .map(|entry| text(&entry.ty))
                .collect::<Vec<_>>(),
            fields
                .iter()
                .map(|field| text(&field.ty))
                .collect::<Vec<_>>(),
        );

        let names: [fn(&Entry) -> String; 3] = [
            |entry| text(&entry.tag),
            |entry| text(&entry.member),
            |entry| text(&entry.binding),
        ];
        for name in names {
            let distinct: BTreeSet<_> = entries.iter().map(name).collect();
            assert_eq!(distinct.len(), entries.len(), "in {}", text(&fields));
        }
    }
}

// Property: the payload of a variant is `Bare` exactly for one unnamed field, and that of a struct
// is always a `List`.
#[test]
fn one_unnamed_field_alone_is_bare_in_a_variant() {
    for fields in field_lists() {
        assert!(
            matches!(Payload::of_struct(&fields), Payload::List(_)),
            "in {}",
            text(&fields),
        );
        assert_eq!(
            matches!(Payload::of_variant(&fields), Payload::Bare(_)),
            matches!(fields, Fields::Unnamed(_)) && fields.len() == 1,
            "in {}",
            text(&fields),
        );
    }
}

// Property: for all fields, the pattern of the declaration and that of the shape bind the same
// names in the same order, and each name is a reserved one, so none stands for a constant of the
// author.
#[test]
fn both_patterns_bind_the_same_reserved_names() {
    for fields in field_lists() {
        for payload in [Payload::of_struct(&fields), Payload::of_variant(&fields)] {
            let members = payload.with_members(&fields, |entry| entry.binding.to_token_stream());

            let declared = bound_names(quote!(module::Item #members));
            let shaped = bound_names(payload.to_pattern());

            assert_eq!(declared.len(), fields.len());
            assert_eq!(declared, shaped, "in {}", text(&fields));
            assert!(
                declared.iter().all(|name| name.starts_with("__")),
                "{declared:?}"
            );
        }
    }
}
