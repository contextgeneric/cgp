//! Each module type in a function takes the form its position and its kind need.

use cgp_macro_core::types::cgp_module::RewriteModuleTypes;
use syn::visit_mut::VisitMut;
use syn::{Item, ItemFn, parse_quote};

use super::{module_names, text};

// Property: the postcondition of `RewriteModuleTypes::in_functions`, in a module without
//   `#[generics]`, for each position of the design report's "Rewriting module types" and each kind
//   of module type:
//   - in a signature, a `where` clause, a `let`, a closure, or a turbofish: `Self::T` for a `pub`
//     type, `T<Self>` for a private type with parameters, and `T` for a private type without;
//   - in an expression or a pattern path: `transfers_types::T` for a struct or an enum with
//     parameters, and `T` for a type without.
// Inputs: `Amount` (`pub`, parameters), `Mismatch` (private enum, parameters), `Marker` (`pub`,
//   none), and `Note` (private, none), each in every position the table lists, with a generic
//   module type's arguments; the expected function is written from the table.
#[test]
fn module_types_take_the_form_of_their_position_and_kind() {
    let items: Vec<Item> = vec![
        parse_quote!(
            pub struct Amount {
                pub currency: Currency,
            }
        ),
        parse_quote!(
            enum Mismatch {
                Pair(Currency, Currency),
                Empty,
            }
        ),
        parse_quote!(
            pub struct Tagged<T> {
                pub currency: Currency,
                pub tag: T,
            }
        ),
        parse_quote!(
            pub struct Marker;
        ),
        parse_quote!(
            struct Note;
        ),
    ];
    let currency: &[&str] = &["Currency"];
    let (_, names) = module_names(
        &items,
        &[
            ("Amount", currency),
            ("Mismatch", currency),
            ("Tagged", currency),
            ("Marker", &[]),
            ("Note", &[]),
        ],
    );

    let mut function: ItemFn = parse_quote! {
        fn check<T>(&self, amount: Amount, mismatch: &Mismatch, marker: Marker, note: Note) -> Vec<Tagged<Amount>>
        where
            T: Into<Amount> + From<Mismatch> + From<Marker> + From<Note>,
        {
            let built: Amount = Amount { currency: amount.currency };
            let pair = Mismatch::Pair(built.currency, built.currency);
            let empty = Mismatch::Empty;
            let marker: Marker = Marker;
            let note: Note = Note;
            let tagged = Vec::<Tagged<Mismatch>>::new();
            let make = |marker: Marker| -> Note { note };
            match mismatch {
                Mismatch::Pair(a, b) => {}
                Mismatch::Empty => {}
            }
            let Amount { currency } = built;
            let Marker = marker;
            Vec::new()
        }
    };

    RewriteModuleTypes::in_functions(&names).visit_item_fn_mut(&mut function);

    let expected: ItemFn = parse_quote! {
        fn check<T>(&self, amount: Self::Amount, mismatch: &Mismatch<Self>, marker: Self::Marker, note: Note) -> Vec<Self::Tagged<Self::Amount>>
        where
            T: Into<Self::Amount> + From<Mismatch<Self> > + From<Self::Marker> + From<Note>,
        {
            let built: Self::Amount = transfers_types::Amount { currency: amount.currency };
            let pair = transfers_types::Mismatch::Pair(built.currency, built.currency);
            let empty = transfers_types::Mismatch::Empty;
            let marker: Self::Marker = Marker;
            let note: Note = Note;
            let tagged = Vec::<Self::Tagged<Mismatch<Self> > >::new();
            let make = |marker: Self::Marker| -> Note { note };
            match mismatch {
                transfers_types::Mismatch::Pair(a, b) => {}
                transfers_types::Mismatch::Empty => {}
            }
            let transfers_types::Amount { currency } = built;
            let Marker = marker;
            Vec::new()
        }
    };

    assert_eq!(text(function), text(expected));
}
