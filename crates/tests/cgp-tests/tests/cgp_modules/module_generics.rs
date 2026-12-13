//! `#[generics]` gives both traits and both impls a parameter: a module type that mentions it
//! takes it after the abstract types, its alias takes it after `Context`, and a type that mentions
//! only it takes no `Context`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(T: Clone)]
pub mod bundles {
    use super::HasCurrencyType;

    /// An item with its price's currency.
    pub struct Priced {
        pub currency: Currency,
        pub item: T,
    }

    /// An item without a currency.
    pub struct Wrapped {
        pub item: T,
    }

    /// Prices an item.
    pub fn price(currency: Currency, item: T) -> Priced {
        Priced { currency, item }
    }

    /// Wraps a copy of an item.
    pub fn wrap(item: &T) -> Wrapped {
        Wrapped { item: item.clone() }
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all T: Clone, the trait `Bundles<T>` builds `Priced<Context, T>` and
//   `Wrapped<T>`, whose fields hold the arguments.
// Relies on: `ModuleTypeNames::uses_context` and `module_generics_of`, which the `module_types`
//   target checks.
// Reaches: `Wrapped` mentions only `T`, so its alias is `Wrapped<T>` without `Context`
//   (`E0091` otherwise), and naming it here checks that form.
#[test]
fn module_generics_reach_the_types_and_the_traits() {
    let priced: Priced<App, u8> = <App as Bundles<u8>>::price("EUR".into(), 4);
    assert_eq!((priced.currency.as_str(), priced.item), ("EUR", 4));

    let wrapped: Wrapped<u8> = <App as Bundles<u8>>::wrap(&5);
    assert_eq!(wrapped.item, 5);
}
