//! A plain import of a module type keeps it opaque, so a consumer reaches it through what the
//! module offers: its builders and getters, the bounds `#[bounds]` declares, or a bound the
//! consumer writes itself.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Clone;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod wallets {
    use super::HasCurrencyType;

    /// A wallet, which every consumer may clone.
    #[bounds(Clone)]
    #[derive(Clone)]
    pub struct Wallet {
        pub currency: Currency,
        pub cents: u64,
    }

    /// A receipt, which consumers may clone only under a bound of their own.
    #[derive(Clone)]
    pub struct Receipt {
        pub cents: u64,
        pub currency: Currency,
    }

    /// Builds a wallet.
    pub fn new_wallet(currency: Currency, cents: u64) -> Wallet {
        Wallet { currency, cents }
    }

    /// Reads a wallet's cents.
    pub fn cents_of(wallet: &Wallet) -> u64 {
        wallet.cents
    }

    /// Builds a receipt.
    pub fn new_receipt(currency: Currency, cents: u64) -> Receipt {
        Receipt { cents, currency }
    }

    /// Reads a receipt's cents.
    pub fn receipt_cents(receipt: &Receipt) -> u64 {
        receipt.cents
    }
}

/// Builds a wallet through the module and clones it through `#[bounds(Clone)]`.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Wallets.Wallet)]
pub fn twin_wallets(&self, #[implicit] currency: &Currency, cents: u64) -> (Wallet, Wallet) {
    let wallet = Self::new_wallet(currency.clone(), cents);
    (wallet.clone(), wallet)
}

/// Clones a receipt under its own bound.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Wallets.Receipt)]
pub fn twin_receipts(&self, #[implicit] currency: &Currency, cents: u64) -> (Receipt, Receipt)
where
    Receipt: Clone,
{
    let receipt = Self::new_receipt(currency.clone(), cents);
    (receipt.clone(), receipt)
}

#[derive(HasField)]
pub struct App {
    pub currency: String,
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: a consumer of an opaque module type builds it through the module's builder, clones it
//   through the `#[bounds]` the trait declares or through its own bound, and reads it through the
//   module's getter.
// Relies on: `#[use_type]`'s plain import, which emits `<Self as Wallets>::Wallet`.
// Reaches: `Receipt` has no `#[bounds]`, so `twin_receipts` clones it only through its own
//   `where Receipt: Clone`.
#[test]
fn plain_consumers_use_the_module_interface() {
    let app = App {
        currency: "EUR".into(),
    };

    let (first, second) = app.twin_wallets(5);
    assert_eq!((App::cents_of(&first), App::cents_of(&second)), (5, 5));

    let (first, second) = app.twin_receipts(7);
    assert_eq!(
        (App::receipt_cents(&first), App::receipt_cents(&second)),
        (7, 7)
    );
}
