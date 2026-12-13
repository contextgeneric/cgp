//! An open import on `#[cgp_module]` gives every function of a second module the first module's
//! struct, and the second module's own types may hold it. The module imports the alias beside
//! the trait, since the open import names it inside the module.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod amounts {
    use super::HasCurrencyType;

    /// An amount of money.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, Amounts.{open Amount})]
pub mod fees {
    use super::{Amount, Amounts, HasCurrencyType};

    /// An amount with the fee charged on it.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Charged {
        pub amount: Amount,
        pub fee: u64,
    }

    /// Charges a fee of one cent in ten on an amount built here.
    pub fn charge(currency: Currency, cents: u64) -> Charged {
        let amount = Amount { currency, cents };
        let Amount { cents, .. } = &amount;
        let fee = cents / 10;
        Charged { amount, fee }
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all contexts, a module with `{open Amount}` builds and reads another module's
//   struct in its functions, and holds it in its own types.
// Relies on: the open import's pin and rewrite on the module's impls, and the module types'
//   parameters, which treat `Amount` as an imported abstract type.
// Reaches: `charge` builds the struct with a literal and reads it through a pattern, both of which
//   an opaque `<Self as Amounts>::Amount` would reject.
#[test]
fn open_imports_reach_a_modules_functions() {
    let charged = App::charge("EUR".into(), 50);
    assert_eq!(charged.fee, 5, "the fee is one cent in ten");
    assert_eq!(
        charged.amount.cents, 50,
        "the charged type holds the amount"
    );
}
