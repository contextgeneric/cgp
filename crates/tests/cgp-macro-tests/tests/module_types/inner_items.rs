//! Each struct and enum with parameters becomes an item of the inner module, and a type without
//! parameters stays, with the module types in its body rewritten for a body over the abstract
//! types.

use cgp_macro_core::types::cgp_module::{inner_item, plain_item};
use quote::ToTokens;
use syn::{Item, parse_quote};

use super::{module_names, text};

// Property: for all module types `T` with parameters `P`, `inner_item` gives a struct or an enum
//   `T` with `P` after its own lifetimes and before its own type parameters, without `#[bounds]`;
//   in its body, a bare struct or enum `U` with parameters `Q` becomes
//   `transfers_types::U<Q, args>`, an alias with parameters becomes its body, transitively, and a
//   type without parameters and a path of two or more segments stay as written. A private type or
//   field becomes `pub(super)`. An alias with parameters gives no item, and `plain_item` alone
//   gives a type without parameters.
// Inputs: a field, a nested field, a generic module type's arguments, a `where` clause, a variant
//   that refers to its own enum, an alias over an alias, a lifetime, private fields, and the types
//   without parameters; the expected items are written from the design of the inner module.
#[test]
fn inner_items_take_their_parameters_and_rewrite_their_bodies() {
    let items: Vec<Item> = vec![
        parse_quote! {
            #[bounds(Clone)]
            #[derive(Clone)]
            pub struct Amount { pub currency: Currency, pub quantity: Quantity }
        },
        parse_quote! {
            struct Ledger<'a, T> where T: Into<Amount> {
                entries: Vec<Option<Box<Amount>>>,
                tag: Tagged<u8>,
                slice: &'a [T],
            }
        },
        parse_quote!(
            pub struct Tagged<T> {
                pub quantity: Quantity,
                pub tag: T,
            }
        ),
        parse_quote!(
            pub enum Chain {
                Link(Amount, Box<Chain>),
                End,
            }
        ),
        parse_quote!(
            pub type Limit = (Currency, Amount);
        ),
        parse_quote!(
            pub type Window = Option<Limit>;
        ),
        parse_quote!(
            pub struct Report {
                pub window: Window,
                pub other: self::Amount,
            }
        ),
        parse_quote!(
            pub struct Marker;
        ),
        parse_quote!(
            pub type Name = String;
        ),
        parse_quote!(
            pub struct Named {
                pub name: Name,
                pub marker: Marker,
            }
        ),
    ];
    let both: &[&str] = &["Currency", "Quantity"];
    let (types, names) = module_names(
        &items,
        &[
            ("Amount", both),
            ("Ledger", both),
            ("Tagged", &["Quantity"]),
            ("Chain", both),
            ("Limit", both),
            ("Window", both),
            ("Report", both),
            ("Marker", &[]),
            ("Name", &[]),
            ("Named", &[]),
        ],
    );

    let inner: Vec<Option<Item>> = vec![
        Some(parse_quote! {
            #[derive(Clone)]
            pub struct Amount<Currency, Quantity> { pub currency: Currency, pub quantity: Quantity }
        }),
        Some(parse_quote! {
            pub(super) struct Ledger<'a, Currency, Quantity, T>
            where T: Into<transfers_types::Amount<Currency, Quantity>> {
                pub(super) entries: Vec<Option<Box<transfers_types::Amount<Currency, Quantity>>>>,
                pub(super) tag: transfers_types::Tagged<Quantity, u8>,
                pub(super) slice: &'a [T],
            }
        }),
        Some(parse_quote! {
            pub struct Tagged<Quantity, T> { pub quantity: Quantity, pub tag: T }
        }),
        Some(parse_quote! {
            pub enum Chain<Currency, Quantity> {
                Link(
                    transfers_types::Amount<Currency, Quantity>,
                    Box<transfers_types::Chain<Currency, Quantity>>
                ),
                End
            }
        }),
        None,
        None,
        Some(parse_quote! {
            pub struct Report<Currency, Quantity> {
                pub window: Option<(Currency, transfers_types::Amount<Currency, Quantity>)>,
                pub other: self::Amount
            }
        }),
        None,
        None,
        None,
    ];
    let without_parameters = ["Marker", "Name", "Named"];

    for ((item, written), inner) in types.iter().zip(&items).zip(inner) {
        let ident = item.ident();
        assert_eq!(
            inner_item(item, &names).map(text),
            inner.map(text),
            "the inner item of {ident}"
        );

        let stays = without_parameters.iter().any(|name| ident == name);
        assert_eq!(
            plain_item(item, &names).map(text),
            stays.then(|| text(written)),
            "the item of {ident} in the author's module"
        );
    }
}

// Property: for all visibilities `v` of a type or a field that moves into the inner module, the
//   item is seen from exactly where it was: one that is private to the author's module becomes
//   `pub(super)`, a path from `super` gets one more `super`, and a path that does not depend on the
//   module's place stays.
// Inputs: one field for each form that Rust has; the expected forms follow from the inner module
//   standing one level deeper.
#[test]
fn a_moved_field_keeps_its_reach() {
    let cases: [(syn::Visibility, syn::Visibility); 8] = [
        (parse_quote!(), parse_quote!(pub(super))),
        (parse_quote!(pub(self)), parse_quote!(pub(super))),
        (parse_quote!(pub(super)), parse_quote!(pub(in super::super))),
        (
            parse_quote!(pub(in super::super)),
            parse_quote!(pub(in super::super::super)),
        ),
        (
            parse_quote!(pub(in super::accounts)),
            parse_quote!(pub(in super::super::accounts)),
        ),
        (parse_quote!(pub(crate)), parse_quote!(pub(crate))),
        (
            parse_quote!(pub(in crate::accounts)),
            parse_quote!(pub(in crate::accounts)),
        ),
        (parse_quote!(pub), parse_quote!(pub)),
    ];

    for (written, expected) in cases {
        let items: Vec<Item> = vec![parse_quote!(
            pub struct Amount {
                #written currency: Currency,
            }
        )];
        let (types, names) = module_names(&items, &[("Amount", &["Currency"])]);
        let expected: Item = parse_quote!(
            pub struct Amount<Currency> {
                #expected currency: Currency,
            }
        );

        assert_eq!(
            inner_item(&types[0], &names).map(text),
            Some(text(expected)),
            "a field under `{}`",
            written.to_token_stream()
        );
    }
}
