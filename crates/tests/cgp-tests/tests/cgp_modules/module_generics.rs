//! `#[generics]` gives both traits and both impls its parameters, and every module type of a
//! generic module takes the context and every module generic: a type that uses only some of them
//! holds the rest in `PhantomData`, with `PhantomData<Self>` for the context.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(T: Clone, U)]
pub mod bundles {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    /// An item with its price's currency, tagged by `U`.
    pub struct Priced {
        pub currency: Currency,
        pub item: T,
        pub tag: PhantomData<U>,
    }

    /// An item without a currency, which names the context through `Self`.
    pub struct Wrapped {
        pub item: T,
        pub context: PhantomData<(Self, U)>,
    }

    /// Prices an item.
    pub fn price(currency: Currency, item: T) -> Priced {
        Priced {
            currency,
            item,
            tag: PhantomData,
        }
    }

    /// Wraps a copy of an item.
    pub fn wrap(item: &T) -> Wrapped {
        Wrapped {
            item: item.clone(),
            context: PhantomData,
        }
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all T: Clone and U, the trait `Bundles<T, U>` builds `Priced<Context, T, U>` and
//   `Wrapped<Context, T, U>`, whose fields hold the arguments, as the module-generics design gives
//   every module type of a generic module the context and every module generic.
// Relies on: `capture_module_generics` and `ModuleTypeNames::uses_context`, which the
//   `module_types` target checks.
// Reaches: `Priced` uses `U` only in `PhantomData`, and `Wrapped` names the context only as
//   `PhantomData<Self>`, so naming both aliases with three arguments checks the capture of each.
#[test]
fn module_generics_reach_the_types_and_the_traits() {
    let priced: Priced<App, u8, bool> = <App as Bundles<u8, bool>>::price("EUR".into(), 4);
    assert_eq!((priced.currency.as_str(), priced.item), ("EUR", 4));

    let wrapped: Wrapped<App, u8, bool> = <App as Bundles<u8, bool>>::wrap(&5);
    assert_eq!(wrapped.item, 5);
}
