//! `#[cgp_type]` in a private module whose author denies every warning, `unreachable_pub` included.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

#![deny(warnings, unreachable_pub)]

mod types {
    use cgp::prelude::*;

    #[cgp_type]
    pub(crate) trait HasAmountType {
        type Amount;
    }

    #[cgp_type { name: PriceTypeAtProviderComponent<Tag>, provider: PriceTypeAtProvider }]
    pub(crate) trait HasPriceTypeAt<Tag> {
        type Price;
    }

    #[allow(non_camel_case_types)]
    #[cgp_type]
    pub(crate) trait HasHandleType {
        type handle_t;
    }

    #[cgp_type(OffsetTypeProvider)]
    pub(crate) trait HasOffsetType {
        #[allow(non_camel_case_types)]
        type offset_t;
    }
}

pub struct App;

impl types::HasAmountType for App {
    type Amount = u64;
}

impl types::HasPriceTypeAt<u8> for App {
    type Price = u32;
}

impl types::HasHandleType for App {
    type handle_t = u8;
}

impl types::HasOffsetType for App {
    type offset_t = u16;
}

// Property: a private abstract type compiles without a warning when no table names its key.
// Concern: a short name that nobody uses is dead code.
// Handled: the impl of the key's marker names the key by its short name.
// Concern: the re-exports and the inner module of a key are `pub`, also beside a trait that is not.
// Handled: each item begins with a token of the macro's, and the lint leaves such an item out.
#[test]
fn an_unused_key_does_not_warn() {
    let amount: <App as types::HasAmountType>::Amount = 2;
    let price: <App as types::HasPriceTypeAt<u8>>::Price = 3;

    assert_eq!(amount * u64::from(price), 6);
}

// Property: an abstract type whose name the author allows compiles without a warning, with the
//   `allow` on the trait or on the type.
// Concern: the names in the key's modules repeat the type's name, outside the `allow`.
// Handled: the private module has the lint levels of the trait and of the type, and they hold for
//   both modules.
#[test]
fn an_allowed_type_name_does_not_warn() {
    let handle: <App as types::HasHandleType>::handle_t = 1;
    let offset: <App as types::HasOffsetType>::offset_t = 2;

    assert_eq!(u16::from(handle) + offset, 3);
}
