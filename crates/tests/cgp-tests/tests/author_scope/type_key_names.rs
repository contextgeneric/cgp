//! `#[cgp_type]` in a private module whose author denies every warning.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

#![deny(warnings)]

mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasAmountType {
        type Amount;
    }

    #[cgp_type { name: PriceTypeAtProviderComponent<Tag>, provider: PriceTypeAtProvider }]
    pub trait HasPriceTypeAt<Tag> {
        type Price;
    }
}

pub struct App;

impl types::HasAmountType for App {
    type Amount = u64;
}

impl types::HasPriceTypeAt<u8> for App {
    type Price = u32;
}

// Property: a private abstract type compiles without a warning when no table names its key.
// Concern: a short name that nobody uses is dead code.
// Handled: the impl of the key's marker names the key by its short name.
#[test]
fn an_unused_key_does_not_warn() {
    let amount: <App as types::HasAmountType>::Amount = 2;
    let price: <App as types::HasPriceTypeAt<u8>>::Price = 3;

    assert_eq!(amount * u64::from(price), 6);
}
