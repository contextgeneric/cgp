//! A module's `use` declarations stay in its body, so it imports the traits its attributes name as
//! any inner module does, and a `pub use` reaches the module's parent through the glob re-export.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

pub mod currencies {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    /// The currency the tests use.
    pub const EURO: &str = "EUR";
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod labels {
    pub use super::currencies::EURO;
    use super::currencies::HasCurrencyType;

    /// A label in a currency.
    pub struct Label {
        pub currency: Currency,
    }

    /// Builds a label.
    pub fn label(currency: Currency) -> Label {
        Label { currency }
    }
}

pub struct App;

delegate_components! {
    App {
        currencies::CurrencyTypeProviderComponent: UseType<&'static str>,
    }
}

// Property: the module's body resolves the trait its attribute names through its own `use`, and
//   its `pub use` re-exports `EURO` into the parent.
// Relies on: the emission of the module as an ordinary inner module, with its `use` declarations.
// Reaches: the test's own module imports neither `HasCurrencyType` nor `EURO`, so only the body's
//   `use` resolves the one and only the re-export reaches the other.
#[test]
fn module_imports_stay_in_its_body() {
    let label: Label<App> = App::label(EURO);
    assert_eq!(label.currency, "EUR");
}
