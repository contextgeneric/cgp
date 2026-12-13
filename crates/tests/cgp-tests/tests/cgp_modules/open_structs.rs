//! An open import gives a consumer a module type's struct: it builds the struct with a literal,
//! destructures it, and reads its fields, for a named struct and a tuple struct, beside a context
//! that stores the struct through its alias.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod ledger {
    use super::HasCurrencyType;

    /// An amount of money.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }

    /// Two currencies, as a tuple struct.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Pair(pub Currency, pub Currency);

    /// The context's limit, which the module reads.
    pub fn limit_of(&self, #[implicit] limit: &Amount) -> u64 {
        limit.cents
    }
}

/// Adds cents to an amount through a literal and a field read.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Ledger.{open Amount})]
pub fn add_cents(&self, amount: &Amount, extra: u64) -> Amount {
    let Amount { currency, cents } = amount.clone();
    Amount {
        currency,
        cents: cents + extra,
    }
}

/// Swaps a pair through a tuple-struct call and tuple-struct patterns, one with a trailing `..`.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Ledger.{open Pair})]
pub fn swap(&self, pair: Pair) -> (Pair, Currency) {
    let Pair(first, ..) = pair.clone();
    let Pair(_, second) = pair;
    (Pair(second, first.clone()), first)
}

#[derive(HasField)]
pub struct App {
    pub limit: Amount<App>,
    pub balance: Amount<App>,
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all contexts, a consumer with `{open Amount}` or `{open Pair}` builds, matches, and
//   reads the module's struct, a named or a tuple struct, and its results are the module's own
//   type, as the context's alias names it.
// Relies on: the open import's pin and rewrite, whose forms `cgp-macro-tests`' `use_type_desugar`
//   target checks; the module's emission, which the `expand_*` snapshots pin.
// Reaches: `App` stores two `Amount<App>` fields, one of which the module reads as an implicit
//   argument, so the context field through the alias and the module's own reads hold together.
#[test]
fn open_consumers_build_and_read_structs() {
    let app = App {
        limit: Amount::<App> {
            currency: "EUR".into(),
            cents: 100,
        },
        balance: Amount::<App> {
            currency: "EUR".into(),
            cents: 5,
        },
    };

    let added = app.add_cents(&app.balance, 2);
    assert_eq!(added.cents, 7, "the literal adds the extra cents");
    assert_eq!(added.currency, "EUR", "the literal keeps the currency");
    assert_eq!(
        app.limit_of(),
        100,
        "the module reads its implicit argument"
    );

    let (swapped, first) = app.swap(Pair::<App> {
        0: "EUR".into(),
        1: "USD".into(),
    });
    assert_eq!(
        swapped,
        Pair::<App> {
            0: "USD".into(),
            1: "EUR".into()
        },
        "the call builds the swapped tuple struct"
    );
    assert_eq!(first, "EUR", "the pattern with `..` reads the first field");
}
