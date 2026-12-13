//! `#[cfg]` on a module type reaches its hidden item, its alias, its associated type, and the
//! type's value on the impl, and `#[cfg]` on a function without predicates reaches its method in
//! the trait and the impl, so an item behind a configuration that is off disappears whole.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod configured {
    use super::HasCurrencyType;

    /// A type behind a configuration that is on.
    #[cfg(test)]
    pub struct Kept {
        pub currency: Currency,
    }

    /// A type behind a configuration that is off, which names a type that does not exist.
    #[cfg(not(test))]
    pub struct Dropped {
        pub currency: Currency,
        pub missing: DoesNotExist,
    }

    /// A function behind a configuration that is on.
    #[cfg(test)]
    pub fn keep(currency: Currency) -> Kept {
        Kept { currency }
    }

    /// A function behind a configuration that is off, which names the dropped type.
    #[cfg(not(test))]
    pub fn drop_it(currency: Currency) -> Dropped {
        unimplemented!()
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: the items behind `#[cfg(not(test))]` leave nothing behind, since their bodies would
//   fail to compile, and the items behind `#[cfg(test)]` stay.
// Relies on: rustc's `#[cfg]` stripping, applied to each item the macro generates.
// Reaches: the dropped type names `DoesNotExist`, so any item generated from it that stayed would
//   fail to compile.
#[test]
fn cfg_reaches_every_generated_item() {
    let kept: Kept<App> = App::keep("EUR".into());
    assert_eq!(kept.currency, "EUR");
}
