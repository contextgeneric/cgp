//! An open import gives a consumer a module type's enum: it builds and matches struct, tuple, and
//! unit variants, with a pattern nested through another open module type.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod outcomes {
    use super::HasCurrencyType;

    /// An amount of money.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }

    /// What became of a transfer.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Outcome {
        Done(Amount),
        Held { amount: Amount, reason: String },
        Cancelled,
    }
}

/// Holds an amount for review.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Outcomes.{open Amount, open Outcome})]
pub fn hold(&self, currency: Currency, cents: u64) -> Outcome {
    Outcome::Held {
        amount: Amount { currency, cents },
        reason: "review".into(),
    }
}

/// Completes a held transfer, and cancels any other.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Outcomes.{open Amount, open Outcome})]
pub fn complete(&self, outcome: Outcome) -> Outcome {
    match outcome {
        Outcome::Held {
            amount: Amount { currency, cents },
            ..
        } => Outcome::Done(Amount { currency, cents }),
        Outcome::Done(_) | Outcome::Cancelled => Outcome::Cancelled,
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all contexts, a consumer with `{open Outcome}` builds each kind of variant and
//   matches each, a struct variant's field through a nested `{open Amount}` pattern included.
// Relies on: the open import's rewrite of variant paths and nested patterns, which
//   `cgp-macro-tests`' `use_type_desugar` target checks.
// Reaches: `complete` takes a held outcome through its struct-variant arm and every other outcome
//   through the tuple- and unit-variant arm, so each arm's rewritten pattern is matched.
#[test]
fn open_consumers_build_and_match_enums() {
    let app = App;

    let held = app.hold("EUR".into(), 5);
    let done = app.complete(held);
    assert_eq!(
        done,
        outcomes::Outcome::<App>::Done(Amount::<App> {
            currency: "EUR".into(),
            cents: 5
        }),
        "a held outcome completes with its amount"
    );
    assert_eq!(
        app.complete(done),
        outcomes::Outcome::<App>::Cancelled,
        "a done outcome is cancelled"
    );
}
