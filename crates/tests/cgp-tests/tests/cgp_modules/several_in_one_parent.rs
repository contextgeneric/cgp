//! Two public modules in one parent export their inner modules side by side, since each inner
//! module has the name of its own module, as `amounts_types` and `rates_types`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.
#![deny(ambiguous_glob_reexports, hidden_glob_reexports)]

use core::fmt::{self, Display, Formatter};

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod amounts {
    use super::HasCurrencyType;

    pub struct Amount {
        pub currency: Currency,
        pub units: u32,
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod rates {
    use super::HasCurrencyType;

    pub struct Rate {
        pub from: Currency,
        pub to: Currency,
    }
}

impl<Currency: Display> Display for amounts_types::Amount<Currency> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.units, self.currency)
    }
}

impl<Currency: Display> Display for rates_types::Rate<Currency> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.from, self.to)
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<&'static str>,
    }
}

// Property: an impl by hand names each module's struct by its path, and the alias over a context is
//   that struct.
#[test]
fn each_module_has_an_inner_module_of_its_own() {
    let amount: Amount<App> = amounts_types::Amount {
        currency: "EUR",
        units: 3,
    };
    let rate: Rate<App> = rates_types::Rate {
        from: "EUR",
        to: "USD",
    };

    assert_eq!(amount.to_string(), "3 EUR");
    assert_eq!(rate.to_string(), "EUR/USD");
}
