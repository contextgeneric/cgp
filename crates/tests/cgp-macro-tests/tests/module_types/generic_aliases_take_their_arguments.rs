//! A generic module alias inlined into a hidden item's body takes the reference's arguments, or its
//! parameters' defaults.

use cgp_macro_core::types::cgp_module::hidden_item;
use syn::{Item, parse_quote};

use super::{module_names, text};

// Property: for all module aliases `A<P = D>` with parameters, a reference `A<X>` in a hidden
//   item's body becomes `A`'s body with `P` replaced by `X`, and a reference `A` without arguments
//   becomes the body with `P` replaced by `D`; the replacement reaches nested positions.
// Inputs: an alias whose own parameter has a default and appears nested in its body, referenced
//   once with an argument and once without; the expected body follows the design report's rule
//   that a module alias becomes its body inside the hidden items, with Rust's meaning of an
//   alias's arguments and defaults.
#[test]
fn generic_alias_takes_the_arguments_or_the_defaults() {
    let items: Vec<Item> = vec![
        parse_quote! { pub type Pair<U = Quantity> = (Currency, Option<U>); },
        parse_quote! { pub struct Holder { pub given: Pair<u8>, pub defaulted: Pair } },
    ];
    let both: &[&str] = &["Currency", "Quantity"];
    let (types, names) = module_names(&items, &[("Pair", both), ("Holder", both)]);

    let expected: Item = parse_quote! {
        #[doc(hidden)]
        pub struct __Holder<Currency, Quantity> {
            pub given: (Currency, Option<u8>),
            pub defaulted: (Currency, Option<Quantity>)
        }
    };

    assert_eq!(
        hidden_item(&types[1], &names).map(text),
        Some(text(expected))
    );
}
