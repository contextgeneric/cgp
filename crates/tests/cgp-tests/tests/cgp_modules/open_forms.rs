//! Open imports in the forms a consumer's body and signature take beyond the plain ones: beside a
//! plain import of the same trait, of two contexts in one item, on a host with a lifetime or a type
//! parameter, and in a closure's pattern, an `if let`, a `let else`, and a struct update.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone + core::fmt::Debug + PartialEq;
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

    /// What became of a transfer.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Outcome {
        Done(Amount),
        Held { amount: Amount },
    }

    /// Holds an amount.
    pub fn hold(amount: Amount) -> Outcome {
        Outcome::Held { amount }
    }
}

/// Builds an amount through an open import and holds it through a plain one of the same trait.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Ledger.{open Amount, Outcome})]
pub fn held(&self, currency: Currency) -> Outcome {
    Self::hold(Amount { currency, cents: 1 })
}

/// The context whose amounts a consumer builds beside its own.
pub trait HasBank {
    type Bank: HasCurrencyType;
}

/// Builds an amount for the context and one for the bank in one item.
#[cgp_fn]
#[use_type(HasBank.Bank, Ledger.{open Amount}, Ledger.{open Amount as BankAmount} in Bank)]
pub fn both(
    &self,
    mine: <Self as HasCurrencyType>::Currency,
    theirs: <Bank as HasCurrencyType>::Currency,
) -> (Amount, BankAmount) {
    (
        Amount {
            currency: mine,
            cents: 2,
        },
        BankAmount {
            currency: theirs,
            cents: 3,
        },
    )
}

/// Borrows an amount's currency through a pattern, on a host with a lifetime.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Ledger.{open Amount})]
pub fn currency_of<'a>(&self, amount: &'a Amount) -> &'a Currency {
    let Amount { currency, .. } = amount;
    currency
}

/// Pairs an amount's cents with a tag, on a host with a type parameter.
#[cgp_fn]
#[use_type(Ledger.{open Amount})]
pub fn tagged<Tag>(&self, amount: &Amount, tag: Tag) -> (u64, Tag) {
    let Amount { cents, .. } = amount;
    (*cents, tag)
}

/// Raises an amount in a closure with a struct update, then reads an outcome through `if let` and
/// `let else`.
#[cgp_fn]
#[use_type(Ledger.{open Amount, open Outcome})]
pub fn settle(&self, outcome: Outcome, amount: Amount) -> u64 {
    let raise = |Amount { cents, .. }: Amount| Amount {
        cents: cents + 1,
        ..amount.clone()
    };
    let raised = raise(amount.clone());

    if let Outcome::Held {
        amount: Amount { cents, .. },
    } = &outcome
    {
        return *cents + raised.cents;
    }

    let Outcome::Done(done) = outcome else {
        return 0;
    };
    done.cents
}

pub struct App;

pub struct Bank;

impl HasBank for App {
    type Bank = Bank;
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    Bank {
        CurrencyTypeProviderComponent: UseType<char>,
    }
}

// Property: for all hosts and body forms, an open import's pin and rewrite compose with a plain
//   import of the same trait, a second open import of another context, the host's own lifetime
//   and type parameters, and closures, `if let`, `let else`, and struct updates.
// Relies on: the open import's rewrite of every pattern and struct expression outside macro
//   invocations, which `cgp-macro-tests`' `use_type_desugar` target checks token by token.
// Reaches: `settle` takes a held outcome through its `if let` and a done one through its
//   `let else`, so both rewritten patterns run, each after the closure's raised amount.
#[test]
fn open_imports_compose_with_hosts_and_body_forms() {
    let app = App;

    let held = app.held("EUR".into());
    let ledger::Outcome::<App>::Held { amount } = held.clone() else {
        panic!("`held` holds the amount");
    };
    assert_eq!(amount.cents, 1, "the open import built the held amount");

    let (mine, theirs) = app.both("EUR".into(), '$');
    assert_eq!(
        (mine.cents, theirs.currency),
        (2, '$'),
        "each context's amount"
    );

    assert_eq!(app.currency_of(&amount), "EUR", "the borrowed currency");
    assert_eq!(app.tagged(&amount, 'x'), (1, 'x'), "the tagged cents");
    assert_eq!(
        app.settle(held, amount.clone()),
        3,
        "a held outcome adds the raised cents"
    );
    assert_eq!(
        app.settle(ledger::Outcome::<App>::Done(amount.clone()), amount),
        1,
        "a done outcome gives its cents"
    );
}
