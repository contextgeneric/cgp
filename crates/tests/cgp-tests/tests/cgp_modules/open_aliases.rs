//! An open import of a module's type alias gives a consumer the alias's body, here a tuple it
//! builds and destructures.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod limits {
    use super::HasCurrencyType;

    /// A limit: a currency and a number of cents.
    pub type Limit = (Currency, u64);
}

/// Doubles a limit's cents.
#[cgp_fn]
#[use_type(Limits.{open Limit})]
pub fn double(&self, limit: Limit) -> Limit {
    let (currency, cents) = limit;
    (currency, cents * 2)
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all contexts, a consumer with `{open Limit}` sees a type alias as its body.
// Relies on: the open import's pin, `Self: Limits<Limit = Limit<Self>>`.
// Reaches: the consumer destructures the tuple, which an opaque `<Self as Limits>::Limit` would
//   reject.
#[test]
fn open_consumers_read_a_type_alias() {
    assert_eq!(App.double(("EUR".into(), 4)), ("EUR".to_owned(), 8));
}
