//! A module type's `#[bounds]` may name a type that the module imports. The impl's predicate names
//! the type through its trait, as `Amount<Self>: PartialEq<<Self as HasCurrencyType>::Currency>`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_module;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: PartialEq;
}

// Shows: the impl of `Transfers` requires
//   `Amount<Self>: PartialEq<<Self as HasCurrencyType>::Currency>`, the bound that the trait's
//   `type Amount` states.
snapshot_cgp_module! {
    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod transfers {
        use super::HasCurrencyType;

        #[bounds(PartialEq<Currency>)]
        pub struct Amount {
            pub currency: Currency,
        }

        pub fn new_amount(currency: Currency) -> Amount {
            Amount { currency }
        }
    }

    expand_transfers(output) {
        insta::assert_snapshot!(output, @"
        mod transfers {
            use super::HasCurrencyType;
            #[doc(hidden)]
            pub mod transfers_types {
                #[allow(unused_imports)]
                use super::*;
                pub struct Amount<Currency> {
                    pub currency: Currency,
                }
            }
            pub type Amount<Context> = transfers_types::Amount<
                <Context as HasCurrencyType>::Currency,
            >;
            ///The trait for the `transfers` module.
            pub trait Transfers: HasCurrencyType {
                ///The `Amount` type.
                type Amount: PartialEq<<Self as HasCurrencyType>::Currency>;
                ///The `new_amount` operation.
                fn new_amount(currency: <Self as HasCurrencyType>::Currency) -> Self::Amount;
            }
            impl<__Context__> Transfers for __Context__
            where
                Self: HasCurrencyType,
                Amount<Self>: PartialEq<<Self as HasCurrencyType>::Currency>,
            {
                ///The `Amount` type.
                type Amount = Amount<Self>;
                fn new_amount(currency: <Self as HasCurrencyType>::Currency) -> Self::Amount {
                    transfers_types::Amount {
                        currency,
                    }
                }
            }
        }
        pub use transfers::*;
        ");
    }
}

impl<Currency: PartialEq> PartialEq<Currency> for transfers_types::Amount<Currency> {
    fn eq(&self, other: &Currency) -> bool {
        self.currency == *other
    }
}

#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Transfers.Amount)]
pub fn is_in_currency(&self, amount: &Amount, currency: &Currency) -> bool {
    amount == currency
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: a consumer that imports a module type without opening it can use the type's bound on an
//   abstract type, for every context whose wired type meets the bound.
#[test]
fn bound_on_an_imported_type_reaches_a_consumer() {
    let amount = App::new_amount("EUR".to_owned());

    assert!(App.is_in_currency(&amount, &"EUR".to_owned()));
    assert!(!App.is_in_currency(&amount, &"USD".to_owned()));
}
