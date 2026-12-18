//! A module type that mentions only an abstract type imported `in` another context projects it on
//! that context, and still takes `Context`, which it names as `PhantomData<Self>`; a type that also
//! mentions an abstract type of the module's context takes `Context` through it.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

/// The context whose currency the module's prices use.
pub struct Bank;

delegate_components! {
    Bank {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

#[cgp_module]
#[use_type(HasUnitType.Unit, HasCurrencyType.Currency in Bank)]
pub mod mixed {
    use super::{Bank, HasCurrencyType, HasUnitType};

    /// A quantity in the context's unit, priced in the bank's currency.
    pub struct Quantity {
        pub unit: Unit,
        pub currency: Currency,
    }

    /// Builds a quantity.
    pub fn quantity(unit: Unit, currency: Currency) -> Quantity {
        Quantity { unit, currency }
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency in Bank)]
pub mod foreign {
    use core::marker::PhantomData;

    use super::{Bank, HasCurrencyType};

    /// A price in the bank's currency, which names the context through `Self`.
    pub struct Price {
        pub currency: Currency,
        pub context: PhantomData<Self>,
    }

    /// Builds a price.
    pub fn price(currency: Currency) -> Price {
        Price {
            currency,
            context: PhantomData,
        }
    }
}

pub struct App;

delegate_components! {
    App {
        UnitTypeProviderComponent: UseType<u8>,
    }
}

// Concern: the alias `Price<Context>` would ignore `Context`, since its body projects on `Bank`
//   (`E0091`).
// Handled: every capturing type takes `Context`, and `Price` names it as `PhantomData<Self>`, which
//   its hidden item takes as `__Context__`, as the module-generics design leaves to the user.
// Property: a context without the abstract type builds a price in the bank's currency.
// Relies on: `UseTypeAttributes::resolved_specs_for`, which keeps the `in Bank` projection.
// Reaches: `App` declares no currency type, so only the projection on `Bank` types `Price<App>`,
//   while `Quantity<App>` needs `App`'s unit.
#[test]
fn foreign_import_takes_the_context_through_self() {
    let price: Price<App> = App::price("EUR".into());
    assert_eq!(price.currency, "EUR");

    let quantity: Quantity<App> = App::quantity(3, "EUR".into());
    assert_eq!((quantity.unit, quantity.currency.as_str()), (3, "EUR"));
}
