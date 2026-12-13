//! A module of types alone generates a trait of associated types, which a context implements
//! through its abstract types alone, and a second module imports those types as opaque ones.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module(TransferData)]
#[use_type(HasCurrencyType.Currency)]
pub mod transfer_types {
    use super::HasCurrencyType;

    /// An amount of money.
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, TransferData.Amount)]
pub mod accounts {
    use super::{HasCurrencyType, TransferData};

    /// An account and its balance, an amount the first module declares.
    pub struct Account {
        pub balance: Amount,
    }

    /// Opens an account.
    pub fn open_account(balance: Amount) -> Account {
        Account { balance }
    }
}

/// A context without fields.
pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: a context that supplies only the abstract types implements a module of types, and a
//   second module's functions take the first module's types through a plain import.
// Relies on: `#[use_type]`'s plain import of `TransferData.Amount`.
// Reaches: `App` has no fields, so only its abstract types satisfy both traits.
#[test]
fn types_only_module_serves_a_second_module() {
    let amount = Amount::<App> {
        currency: "EUR".into(),
        cents: 9,
    };
    let account: Account<App> = App::open_account(amount);
    assert_eq!(account.balance.cents, 9);
}
