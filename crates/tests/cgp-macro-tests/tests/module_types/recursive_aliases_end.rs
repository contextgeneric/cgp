//! A recursive module alias is inlined once, so the expansion ends.

use cgp_macro_core::types::cgp_module::hidden_item;
use syn::{Item, parse_quote};

use super::{module_names, text};

// Concern: inlining a module alias into a hidden item's body would never end for an alias that
//   names itself, so the macro would overflow its stack instead of leaving the alias for rustc,
//   which rejects a recursive alias (`E0391`).
// Handled: `RewriteModuleTypes` records the aliases it is inlining and leaves a nested reference to
//   one of them as written.
// Property: for all aliases `A` that name themselves, a hidden item that names `A` gets `A`'s body
//   once, with the inner `A` as written.
// Inputs: an alias whose body names it, inside a struct's field, the smallest module that would
//   recurse without the guard; Rust rejects the alias itself, so the expected body keeps the inner
//   reference for rustc to report.
#[test]
fn recursive_alias_is_inlined_once() {
    let items: Vec<Item> = vec![
        parse_quote!(
            pub type Chain = (Currency, Option<Box<Chain>>);
        ),
        parse_quote!(
            pub struct Holder {
                pub chain: Chain,
            }
        ),
    ];
    let currency: &[&str] = &["Currency"];
    let (types, names) = module_names(&items, &[("Chain", currency), ("Holder", currency)]);

    let expected: Item = parse_quote! {
        #[doc(hidden)]
        pub struct __Holder<Currency> { pub chain: (Currency, Option<Box<Chain>>) }
    };

    assert_eq!(
        hidden_item(&types[1], &names).map(text),
        Some(text(expected))
    );
}
