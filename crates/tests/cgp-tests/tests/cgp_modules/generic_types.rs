//! A public module type with its own type parameter becomes a generic associated type: the hidden
//! item takes the abstract types before its own parameter, the alias takes `Context` before it,
//! and a consumer names the type through the trait with its argument.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod ledgers {
    use super::HasCurrencyType;

    /// A value tagged with a currency.
    pub struct Tagged<T> {
        pub currency: Currency,
        pub value: T,
    }

    /// Tags a value.
    pub fn tag<T>(currency: Currency, value: T) -> Tagged<T> {
        Tagged { currency, value }
    }

    /// Reads a tagged value.
    pub fn untag<T>(tagged: Tagged<T>) -> T {
        tagged.value
    }
}

/// Tags a count, naming the generic associated type with its argument.
pub fn tag_count<C: Ledgers>(currency: C::Currency, count: u8) -> <C as Ledgers>::Tagged<u8> {
    C::tag(currency, count)
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all T, the module's functions over `Tagged<T>` round-trip the value: untag(tag(c,
//   v)) == v.
// Relies on: the rewrite of `Tagged<T>` in signatures to `Self::Tagged<T>`, which the
//   `module_types` target checks.
// Reaches: `tag_count` names `<C as Ledgers>::Tagged<u8>`, which only a generic associated type
//   accepts, and the context alias `Tagged<App, u8>` names the same struct.
#[test]
fn generic_module_type_round_trips_its_value() {
    let tagged = tag_count::<App>("EUR".into(), 3);
    assert_eq!(tagged.currency, "EUR");
    let tagged: Tagged<App, u8> = tagged;
    assert_eq!(App::untag(tagged), 3);
}
