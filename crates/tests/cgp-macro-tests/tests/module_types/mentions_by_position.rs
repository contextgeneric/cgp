//! A module type's mentions come from every type position of its item, and only from names the
//! module declares.

use cgp_macro_core::types::cgp_module::collect_type_mentions;
use syn::{Item, parse_quote};

use super::{idents, mentions};

// Property: for all module types, `collect_type_mentions` returns the declared aliases named as
//   bare paths and the declared module types named as single-segment paths, in fields, variant
//   payloads, alias bodies, generics, and `where` clauses, and nothing else.
// Inputs: one item per position, a type nested inside a standard type, and the names that must not
//   count: a path of two segments, a type's own parameter, and a type the module does not declare.
#[test]
fn mentions_come_from_every_type_position() {
    let params = idents(&["Currency", "Quantity"]);
    let module_types = idents(&["Amount", "Chain"]);

    let cases: Vec<(Item, _)> = vec![
        (
            parse_quote!(
                pub struct Amount {
                    pub currency: Currency,
                    pub quantity: Quantity,
                }
            ),
            mentions("Amount", &["Currency", "Quantity"], &[]),
        ),
        (
            parse_quote!(
                struct Ledger {
                    entries: Vec<Option<Box<Amount>>>,
                }
            ),
            mentions("Ledger", &[], &["Amount"]),
        ),
        (
            parse_quote!(
                enum Chain {
                    Link(Amount, Box<Chain>),
                    Fee { quantity: Quantity },
                    End,
                }
            ),
            mentions("Chain", &["Quantity"], &["Amount", "Chain"]),
        ),
        (
            parse_quote!(
                type Limit = (Currency, Amount);
            ),
            mentions("Limit", &["Currency"], &["Amount"]),
        ),
        (
            parse_quote!(
                struct Owned<T>
                where
                    Currency: ToOwned,
                {
                    value: T,
                }
            ),
            mentions("Owned", &["Currency"], &[]),
        ),
        (
            parse_quote!(
                struct Defaulted<T = Quantity> {
                    value: T,
                }
            ),
            mentions("Defaulted", &["Quantity"], &[]),
        ),
        (
            parse_quote!(
                struct Unrelated<T> {
                    a: self::Amount,
                    b: T,
                    c: Other,
                    d: crate::Currency,
                }
            ),
            mentions("Unrelated", &[], &[]),
        ),
    ];

    for (item, expected) in cases {
        let actual = collect_type_mentions(&item, &params, &module_types);
        assert_eq!(
            actual.as_ref(),
            Some(&expected),
            "mentions of {}",
            quote::quote!(#item)
        );
    }

    let function: Item = parse_quote!(
        fn amount() -> Amount {}
    );
    assert_eq!(
        collect_type_mentions(&function, &params, &module_types),
        None,
        "a function is not a module type"
    );
}
