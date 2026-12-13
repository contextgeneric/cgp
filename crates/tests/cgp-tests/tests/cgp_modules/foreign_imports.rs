//! A module type that mentions only an abstract type imported `in` another context projects it on
//! that context, so its alias takes no `Context`, as a type that mentions only module generics.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

/// The context whose currency the module's prices use.
pub struct Bank;

delegate_components! {
    Bank {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency in Bank)]
pub mod foreign {
    use super::{Bank, HasCurrencyType};

    /// A price in the bank's currency.
    pub struct Price {
        pub currency: Currency,
    }

    /// Builds a price.
    pub fn price(currency: Currency) -> Price {
        Price { currency }
    }
}

pub struct App;

// Concern: the alias `Price<Context>` would ignore `Context`, since its body projects on `Bank`
//   (`E0091`).
// Handled: `ModuleTypeNames::uses_context` leaves the foreign aliases out, so the alias is `Price`
//   without parameters, and the trait's value is `Price` for every context.
// Property: a context without the abstract type builds a price in the bank's currency.
#[test]
fn foreign_import_takes_no_context() {
    let price: Price = App::price("EUR".into());
    assert_eq!(price.currency, "EUR");
}
