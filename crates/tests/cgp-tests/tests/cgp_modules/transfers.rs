//! The design's `transfers` module run end to end: public functions build and read module types,
//! `validate_transfer` raises through `#[handle_error]` and checks the currency through a private
//! function that returns a private module type, and a context stores a module type through its
//! alias.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use core::fmt::Display;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;

#[cgp_type]
pub trait HasUserIdType {
    type UserId: Display + PartialEq;
}

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Display + PartialEq;
}

#[cgp_type]
pub trait HasQuantityType {
    type Quantity: Display + PartialOrd + Clone;
}

#[cgp_module]
#[use_type(HasUserIdType.UserId, HasCurrencyType.Currency, HasQuantityType.Quantity)]
#[handle_error]
pub mod transfers {
    use super::{HasCurrencyType, HasQuantityType, HasUserIdType};

    /// An amount of money in one currency.
    #[bounds(Clone)]
    #[derive(Clone, Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    /// A transfer that passed the context's checks.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Transfer {
        pub sender: UserId,
        pub recipient: UserId,
        pub amount: Amount,
    }

    struct Mismatch {
        found: Currency,
    }

    /// Builds an amount of money.
    pub fn new_amount(currency: Currency, quantity: Quantity) -> Amount {
        Amount { currency, quantity }
    }

    /// Reads an amount's quantity.
    pub fn quantity_of(amount: &Amount) -> Quantity {
        amount.quantity.clone()
    }

    /// Checks a transfer against the context's limit.
    pub fn validate_transfer(
        &self,
        #[implicit] base_currency: &Currency,
        #[implicit] max_quantity: &Quantity,
        sender: UserId,
        recipient: UserId,
        amount: Amount,
    ) -> Result<Transfer, Error> {
        if sender == recipient {
            return Err(raise_error!("{sender} cannot send money to themselves"));
        }

        if let Some(mismatch) = self.check_currency(&amount, base_currency) {
            return Err(raise_error!(
                "expected {}, not {}",
                base_currency,
                mismatch.found
            ));
        }

        if amount.quantity > *max_quantity {
            return Err(raise_error!(
                "{} {} exceeds the limit of {} {}",
                amount.quantity,
                amount.currency,
                max_quantity,
                base_currency,
            ));
        }

        Ok(Transfer {
            sender,
            recipient,
            amount,
        })
    }

    fn check_currency(&self, amount: &Amount, expected: &Currency) -> Option<Mismatch> {
        if amount.currency != *expected {
            return Some(Mismatch {
                found: amount.clone().currency,
            });
        }
        None
    }
}

/// Formats a raised message into the `String` error.
#[cgp_impl(new RaiseFormatted)]
#[use_type(HasErrorType.{Error = String})]
impl<'a> cgp::core::error::ErrorRaiser<FormattedArguments<'a>> {
    fn raise_error(message: FormattedArguments<'a>) -> Error {
        format!("{message:?}")
    }
}

#[derive(HasField)]
pub struct App {
    pub base_currency: String,
    pub max_quantity: u64,
    pub balance: Amount<App>,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFormatted,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        UserIdTypeProviderComponent: UseType<u64>,
        CurrencyTypeProviderComponent: UseType<String>,
        QuantityTypeProviderComponent: UseType<u64>,
    }
}

fn app() -> App {
    App {
        base_currency: "EUR".into(),
        max_quantity: 1000,
        balance: Amount::<App> {
            currency: "EUR".into(),
            quantity: 40,
        },
    }
}

// Property: for all contexts that meet the module's predicates, validate_transfer rejects a
//   transfer in another currency through the private check_currency, and accepts one within the
//   limit.
// Relies on: the rewrite by position and the private impl's predicates, whose unit tests are in
//   `cgp-macro-tests`' `module_types` target.
// Reaches: the sender and recipient differ and the quantity is within the limit, so only the
//   currency check can reject the first transfer. Each check formats its own message through
//   `raise_error!`, so the message names the check that ran.
#[test]
fn validate_transfer_checks_currency_through_private_function() {
    let app = app();
    let usd = App::new_amount("USD".into(), 5);
    assert_eq!(
        app.validate_transfer(1, 2, usd).unwrap_err(),
        "expected EUR, not USD"
    );

    let transfer = app
        .validate_transfer(1, 2, App::new_amount("EUR".into(), 5))
        .unwrap();
    assert_eq!(App::quantity_of(&transfer.amount), 5);
}

// Property: validate_transfer rejects a transfer to oneself and one past the limit, each with
//   its own message, so the public function's own checks run in the order it writes them.
// Reaches: the first input differs from a valid transfer only in its recipient, and the second
//   only in its quantity.
#[test]
fn validate_transfer_rejects_self_transfers_and_limits() {
    let app = app();
    let eur = |quantity| App::new_amount("EUR".into(), quantity);

    assert_eq!(
        app.validate_transfer(1, 1, eur(5)).unwrap_err(),
        "1 cannot send money to themselves"
    );
    assert_eq!(
        app.validate_transfer(1, 2, eur(1001)).unwrap_err(),
        "1001 EUR exceeds the limit of 1000 EUR"
    );
}

// Property: a context field typed by a module type's alias, `Amount<App>`, holds the struct the
//   module's functions read, without the cycle that `<App as Transfers>::Amount` would make.
// Reaches: `App` holds the field, so its `HasField` impl must not need `App: Transfers`.
#[test]
fn context_field_holds_a_module_type_through_its_alias() {
    let app = app();
    assert_eq!(App::quantity_of(&app.balance), 40);
}
