//! A module type with its own parameters is mentioned with its arguments.

use cgp_macro_core::types::cgp_module::collect_type_mentions;
use syn::{Item, parse_quote};

use super::{idents, mentions};

// Concern: `bare_alias_ident`, which the design report's sketch reuses for module types, accepts
//   only a path without arguments, so a field `Tagged<u8>` would not count as a mention of the
//   generic module type `Tagged`, and its holder would miss `Tagged`'s parameters.
// Handled: `collect_type_mentions` counts a single-segment path of a module type whatever its
//   arguments, and still reads the arguments for more mentions.
// Property: for all generic module types `T`, a field `T<args>` mentions `T` and whatever `args`
//   mention.
// Inputs: a generic module type with a non-module argument, with another module type as its
//   argument, and with an abstract-type alias as its argument, so each kind of argument is read.
#[test]
fn generic_module_type_is_mentioned_with_its_arguments() {
    let params = idents(&["Currency", "Quantity"]);
    let module_types = idents(&["Tagged", "Amount"]);

    let item: Item = parse_quote! {
        pub struct Holder {
            pub tag: Tagged<u8>,
            pub amounts: Tagged<Vec<Amount>>,
            pub currency: Tagged<Currency>,
        }
    };

    assert_eq!(
        collect_type_mentions(&item, &params, &module_types),
        Some(mentions("Holder", &["Currency"], &["Tagged", "Amount"])),
    );
}
