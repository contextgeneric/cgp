//! The macro rejects each name that would mean two things in its expansion; each input here sits
//! beside one of those rejections and compiles: a struct `AmountRecord` beside `Amount`, a field
//! named `context`, and an `Error` struct in a module without `#[handle_error]`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod records {
    use super::HasCurrencyType;

    /// An amount.
    pub struct Amount {
        pub currency: Currency,
    }

    /// A record of an amount, whose name starts with another type's.
    pub struct AmountRecord {
        pub amount: Amount,
        pub context: String,
    }

    /// An error of the module's own, without `#[handle_error]`.
    pub struct Error {
        pub reason: String,
    }

    /// Records an amount.
    pub fn record(amount: Amount, context: String) -> AmountRecord {
        AmountRecord { amount, context }
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: names beside the rejected ones compile and keep their meaning.
// Relies on: the collision checks, whose rejections `parser_rejections/cgp_module.rs` pins.
// Reaches: `AmountRecord` lacks the `__` prefix of a hidden name, `context` names a field rather
//   than a type, and an `Error` struct is rejected only under `#[handle_error]`.
#[test]
fn near_misses_of_the_rejections_compile() {
    let record = App::record(
        Amount::<App> {
            currency: "EUR".into(),
        },
        "ledger".into(),
    );
    assert_eq!(
        (record.amount.currency.as_str(), record.context.as_str()),
        ("EUR", "ledger")
    );

    let error = Error {
        reason: "none".into(),
    };
    assert_eq!(error.reason, "none");
}
