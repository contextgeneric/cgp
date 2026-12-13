//! Each module type emits its hidden item, or itself without parameters, with the module types in
//! its body rewritten for a body over the abstract types.

use cgp_macro_core::types::cgp_module::hidden_item;
use syn::{Item, parse_quote};

use super::{module_names, text};

// Property: for all module types `T` with parameters `P`, `hidden_item` emits a struct or an enum
//   as `__T` with `P` after its own lifetimes and before its own type parameters, marked
//   `#[doc(hidden)]`, without `#[bounds]`; in its body, a bare struct or enum `U` with parameters
//   `Q` becomes `__U<Q, args>`, an alias with parameters becomes its body, transitively, and a type
//   without parameters and a path of two or more segments stay as written. An alias with
//   parameters emits no item, and a type without parameters emits itself.
// Inputs: a field, a nested field, a generic module type's arguments, a `where` clause, a variant
//   that refers to its own enum, an alias over an alias, a lifetime, and the types without
//   parameters; the expected items are written from the design report's "Module types".
#[test]
fn hidden_items_take_their_parameters_and_rewrite_their_bodies() {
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

    let expected: Vec<Option<Item>> = vec![
        Some(parse_quote! {
            #[derive(Clone)]
            #[doc(hidden)]
            pub struct __Amount<Currency, Quantity> { pub currency: Currency, pub quantity: Quantity }
        }),
        Some(parse_quote! {
            #[doc(hidden)]
            struct __Ledger<'a, Currency, Quantity, T> where T: Into<__Amount<Currency, Quantity>> {
                entries: Vec<Option<Box<__Amount<Currency, Quantity>>>>,
                tag: __Tagged<Quantity, u8>,
                slice: &'a [T],
            }
        }),
        Some(parse_quote! {
            #[doc(hidden)]
            pub struct __Tagged<Quantity, T> { pub quantity: Quantity, pub tag: T }
        }),
        Some(parse_quote! {
            #[doc(hidden)]
            pub enum __Chain<Currency, Quantity> {
                Link(__Amount<Currency, Quantity>, Box<__Chain<Currency, Quantity>>),
                End
            }
        }),
        None,
        None,
        Some(parse_quote! {
            #[doc(hidden)]
            pub struct __Report<Currency, Quantity> {
                pub window: Option<(Currency, __Amount<Currency, Quantity>)>,
                pub other: self::Amount
            }
        }),
        Some(parse_quote!(
            pub struct Marker;
        )),
        Some(parse_quote!(
            pub type Name = String;
        )),
        Some(parse_quote!(
            pub struct Named {
                pub name: Name,
                pub marker: Marker,
            }
        )),
    ];

    for (item, expected) in types.iter().zip(expected) {
        assert_eq!(
            hidden_item(item, &names).map(text),
            expected.map(text),
            "the hidden item of {}",
            item.ident()
        );
    }
}
