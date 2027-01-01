//! Each module type with parameters gets an alias over one `Context` parameter.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use cgp_macro_core::types::cgp_module::context_alias;
use syn::{Item, ItemType, Type, parse_quote};

use super::{module_names, text};

// Property: for all module types `T` whose parameters are abstract types, `context_alias` emits
//   `vis type T<Context, own params> = body;`, whose body is `__T` over the parameters, or the
//   alias's own body with its module types rewritten, and whose abstract types are projections on
//   `Context`; it carries the doc comment and `#[cfg]` without the derives, adds
//   `#[allow(dead_code)]` to a private alias, and drops the own parameters' bounds. A type without
//   parameters gets no alias.
// Inputs: a `pub` struct with a doc and a `#[cfg]`, a generic struct with a bound, a private struct
//   with a lifetime, an alias over an alias, and a type without parameters; the expected aliases
//   are written from the design report's "Module types".
#[test]
fn aliases_project_the_abstract_types_on_context() {
    let items: Vec<Item> = vec![
        parse_quote! {
            /// An amount.
            #[cfg(feature = "money")]
            #[derive(Clone)]
            pub struct Amount { pub currency: Currency, pub quantity: Quantity }
        },
        parse_quote!(
            pub struct Tagged<T: Clone> {
                pub quantity: Quantity,
                pub tag: T,
            }
        ),
        parse_quote!(
            struct Ledger<'a> {
                entries: &'a [Amount],
            }
        ),
        parse_quote!(
            pub type Limit = (Currency, Amount);
        ),
        parse_quote!(
            pub type Window = Option<Limit>;
        ),
        parse_quote!(
            pub struct Marker;
        ),
    ];
    let both: &[&str] = &["Currency", "Quantity"];
    let (types, names) = module_names(
        &items,
        &[
            ("Amount", both),
            ("Tagged", &["Quantity"]),
            ("Ledger", both),
            ("Limit", both),
            ("Window", both),
            ("Marker", &[]),
        ],
    );

    let imports = UseTypeAttributes {
        attributes: vec![
            syn::parse_str::<UseTypeAttribute>("HasCurrencyType.Currency").unwrap(),
            syn::parse_str::<UseTypeAttribute>("HasQuantityType.Quantity").unwrap(),
        ],
    };
    let context: Type = parse_quote!(Context);
    let specs = imports.resolved_specs_for(&context).unwrap();

    let expected: Vec<Option<ItemType>> = vec![
        Some(parse_quote! {
            /// An amount.
            #[cfg(feature = "money")]
            pub type Amount<Context> = transfers_types::Amount<
                <Context as HasCurrencyType>::Currency,
                <Context as HasQuantityType>::Quantity
            >;
        }),
        Some(parse_quote! {
            pub type Tagged<Context, T> = transfers_types::Tagged<<Context as HasQuantityType>::Quantity, T>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Ledger<'a, Context> = transfers_types::Ledger<
                'a,
                <Context as HasCurrencyType>::Currency,
                <Context as HasQuantityType>::Quantity
            >;
        }),
        Some(parse_quote! {
            pub type Limit<Context> = (
                <Context as HasCurrencyType>::Currency,
                transfers_types::Amount<<Context as HasCurrencyType>::Currency, <Context as HasQuantityType>::Quantity>
            );
        }),
        Some(parse_quote! {
            pub type Window<Context> = Option<(
                <Context as HasCurrencyType>::Currency,
                transfers_types::Amount<<Context as HasCurrencyType>::Currency, <Context as HasQuantityType>::Quantity>
            )>;
        }),
        None,
    ];

    for (item, expected) in types.iter().zip(expected) {
        assert_eq!(
            context_alias(item, &specs, &names).map(text),
            expected.map(text),
            "the alias of {}",
            item.ident()
        );
    }
}
