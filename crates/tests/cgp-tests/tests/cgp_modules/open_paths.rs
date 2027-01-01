//! An open import names the module's alias at the trait's path, renamed or not, and over the
//! import's context, `in` another context included, on `#[cgp_fn]` and on `#[cgp_impl]`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

pub mod bank {
    use cgp::prelude::*;

    use super::HasCurrencyType;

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
    }
}

/// Another amount type, which the renamed import keeps apart from the module's.
pub struct Amount;

/// Builds an amount through a renamed import of a trait named by its path.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, bank::Ledger.{open Amount as Money})]
pub fn money(&self, currency: Currency) -> Money {
    Money { currency, cents: 3 }
}

/// The context whose amounts a consumer builds.
pub trait HasBank {
    type Bank: HasCurrencyType;
}

/// Builds an amount for the bank, another context.
#[cgp_fn]
#[use_type(HasBank.Bank, bank::Ledger.{open Amount as BankAmount} in Bank)]
pub fn bank_amount(&self, currency: <Bank as HasCurrencyType>::Currency) -> BankAmount {
    BankAmount { currency, cents: 9 }
}

#[cgp_component(CentsReader)]
#[use_type(bank::Ledger.Amount)]
pub trait CanReadCents {
    fn read_cents(&self, amount: &Amount) -> u64;
}

#[cgp_impl(new ReadCents)]
#[use_type(bank::Ledger.{open Amount})]
impl CentsReader {
    fn read_cents(&self, amount: &Amount) -> u64 {
        let Amount { cents, .. } = amount;
        *cents
    }
}

pub struct App;

pub struct Bank;

impl HasBank for App {
    type Bank = Bank;
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
        CentsReaderComponent: ReadCents,
    }
}

delegate_components! {
    Bank {
        CurrencyTypeProviderComponent: UseType<char>,
    }
}

// Property: for all open imports, the pin and the rewrite name the module's alias at the trait's
//   path, under the type's own name whatever its local name, over the import's context.
// Relies on: the open import's alias path, which `cgp-macro-tests`' `use_type_desugar` target
//   checks.
// Reaches: the crate root declares its own `Amount`, so only the alias at `bank::` builds the
//   module's struct; `bank_amount` takes a `char`, which only `Bank`'s currency accepts, so its
//   struct is built over `Bank`.
#[test]
fn open_imports_follow_the_trait_path_and_context() {
    let app = App;

    let money = app.money("USD".into());
    assert_eq!(
        money.cents, 3,
        "the renamed import builds the module's struct"
    );
    assert_eq!(
        app.read_cents(&money),
        3,
        "the provider reads it through its own open import"
    );
    assert_eq!(
        app.bank_amount('$').currency,
        '$',
        "the bank's amount takes its currency"
    );
}
