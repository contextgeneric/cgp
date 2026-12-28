//! An item nested in a module function's body keeps its module types as written.

use cgp_macro_core::types::cgp_module::RewriteModuleTypes;
use syn::visit_mut::VisitMut;
use syn::{Item, ItemFn, parse_quote};

use super::{module_names, text};

// Concern: a nested `fn` or `struct` in a body cannot name `Self` (`E0401`, the design report's
//   probe p29), so rewriting its `Amount` to `Self::Amount` would turn a body that compiles into
//   one that fails.
// Handled: `RewriteModuleTypes::in_functions` does not descend into nested items.
// Property: for all functions, `RewriteModuleTypes::in_functions` leaves every item nested in the
//   body as written, while it still rewrites the body around it.
// Inputs: one nested `fn` and one nested `struct` that each name `Amount` beside a signature that
//   names it, so the expected function shows the outer rewrite next to the unchanged nested items.
#[test]
fn nested_items_keep_their_module_types() {
    let items: Vec<Item> = vec![parse_quote!(
        pub struct Amount {
            pub currency: Currency,
        }
    )];
    let (_, names) = module_names(&items, &[("Amount", &["Currency"])]);

    let mut function: ItemFn = parse_quote! {
        fn outer(&self) -> Amount {
            fn inner(amount: Amount) -> Amount { Amount { currency: amount.currency } }
            struct Local { amount: Amount }
            self.make()
        }
    };

    RewriteModuleTypes::in_functions(&names).visit_item_fn_mut(&mut function);

    let expected: ItemFn = parse_quote! {
        fn outer(&self) -> Self::Amount {
            fn inner(amount: Amount) -> Amount { Amount { currency: amount.currency } }
            struct Local { amount: Amount }
            self.make()
        }
    };

    assert_eq!(text(function), text(expected));
}
