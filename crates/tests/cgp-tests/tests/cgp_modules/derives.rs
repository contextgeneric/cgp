//! Derives on a module type bound its abstract types, not the context: the struct takes the
//! abstract types as its parameters, so a context that implements neither `Clone` nor `Debug`
//! still holds, clones, and prints a module type whose abstract types do.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    use super::HasCurrencyType;

    /// A price.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Price {
        pub currency: Currency,
        pub cents: u64,
    }
}

/// A context that is neither `Clone` nor `Debug`.
pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all contexts C whose Currency is Clone, Debug, and PartialEq, Price<C> is too,
//   whatever C implements.
// Concern: a module type parameterized by the context, as `Price<C>`, would take the derives'
//   bounds on C itself.
// Handled: the struct is `prices_types::Price<Currency>`, so the derives bound only `Currency`.
// Relies on: the inference of module-type parameters, which `cgp-macro-tests`' `module_types`
//   target checks.
// Reaches: `App` implements neither `Clone` nor `Debug`, so a derive that bounded the context would
//   fail to compile.
#[test]
fn derives_bound_the_abstract_types_not_the_context() {
    let price: Price<App> = Price::<App> {
        currency: "EUR".into(),
        cents: 250,
    };
    let copy = price.clone();
    assert_eq!(copy, price);
}

// Property: for all module types `T`, a derived `Debug` prints the name that the author gave `T`.
#[test]
fn a_derived_debug_prints_the_written_name() {
    let price = Price::<App> {
        currency: "EUR".into(),
        cents: 250,
    };
    assert_eq!(
        format!("{price:?}"),
        r#"Price { currency: "EUR", cents: 250 }"#
    );
}
