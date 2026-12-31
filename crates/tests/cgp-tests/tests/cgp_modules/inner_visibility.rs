//! A module type stands in an inner module, and its private and restricted parts are still seen
//! from where the author's module says.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

pub mod ledger {
    use cgp::prelude::*;

    use super::HasCurrencyType;

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod entries {
        use super::HasCurrencyType;

        pub struct Entry {
            pub currency: Currency,
            note: String,
            pub(super) line: u32,
            pub(in super::super) page: u32,
        }

        struct Draft(Currency, pub(self) u32);

        pub fn new_entry(currency: Currency, line: u32) -> Entry {
            let Draft(currency, line) = Self::new_draft(currency, line);
            Entry {
                currency,
                note: "new".to_owned(),
                line,
                page: 1,
            }
        }

        pub fn note_of(entry: &Entry) -> &str {
            &entry.note
        }

        fn new_draft(currency: Currency, line: u32) -> Draft {
            Draft(currency, line)
        }
    }

    pub fn line_of(entry: &Entry<super::App>) -> u32 {
        entry.line
    }
}

use ledger::{Entries, line_of};

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<&'static str>,
    }
}

// Property: a private type and a private field of a module type are used by the module's functions,
//   a `pub(super)` field by the module's parent, and a `pub(in super::super)` field one level
//   above.
// Reaches: `new_entry` builds and takes apart the private `Draft`, `note_of` reads the private
//   `note`, `line_of` stands in the parent, and this test above it.
#[test]
fn each_part_is_seen_from_where_the_module_says() {
    let entry = App::new_entry("EUR", 7);

    assert_eq!(App::note_of(&entry), "new");
    assert_eq!(line_of(&entry), 7);
    assert_eq!((entry.currency, entry.page), ("EUR", 1));
}
