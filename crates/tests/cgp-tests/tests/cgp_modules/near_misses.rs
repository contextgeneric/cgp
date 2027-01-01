//! The macro rejects each name that would mean two things in its expansion; each input here sits
//! beside one of those rejections and compiles: a struct `AmountRecord` beside `Amount`, a field
//! named `context`, and an `Error` struct in a module without `#[handle_error]`; beside the
//! rejection of a `pub` type's own lifetime, a `pub` type that borrows for the module's lifetime;
//! beside the rejection of an implicit argument that names its function's generic, one that names
//! the module's const; and beside the rejection of a `#[generics]` parameter named like an imported
//! alias, one named apart from it.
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

/// A module whose `pub` type borrows for the module's lifetime and whose implicit argument names
/// the module's const.
#[cgp_module]
#[generics('a, const N: usize)]
pub mod windows {
    use core::marker::PhantomData;

    /// A name borrowed for the module's lifetime, with `N` slots.
    pub struct Window {
        pub name: &'a str,
        pub slots: [u8; N],
        pub context: PhantomData<Self>,
    }

    /// A window over the context's `slots` field.
    pub fn window(&self, #[implicit] slots: [u8; N], name: &'a str) -> Window {
        Window {
            name,
            slots,
            context: PhantomData,
        }
    }
}

/// A module whose `#[generics]` parameter, `Currencies`, is named apart from its import,
/// `Currency`.
#[cgp_module]
#[generics(Currencies)]
#[use_type(HasCurrencyType.Currency)]
pub mod ledgers {
    use super::HasCurrencyType;

    /// An entry in the context's currency, tagged by the module's parameter.
    pub struct Entry {
        pub currency: Currency,
        pub tag: Currencies,
    }

    /// Builds an entry.
    pub fn entry(currency: Currency, tag: Currencies) -> Entry {
        Entry { currency, tag }
    }
}

#[derive(HasField)]
pub struct App {
    pub slots: [u8; 2],
}

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: names beside the rejected ones compile and keep their meaning.
// Relies on: the collision checks, whose rejections `parser_rejections/cgp_module.rs` pins.
// Reaches: `AmountRecord` only starts with the name of another type, `context` names a field
//   rather than a type, an `Error` struct is rejected only under `#[handle_error]`, `Window`
//   borrows for `'a` without a lifetime of its own, `slots`' type names the module's `N`, which
//   the impl's `HasField` bound can see, rather than a parameter of `window`, and `Entry` holds
//   both the import `Currency` and the module's parameter `Currencies`, which keep apart.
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

    let app = App { slots: [1, 2] };
    let window: Window<'_, App, 2> = app.window("left");
    assert_eq!((window.name, window.slots), ("left", [1, 2]));

    let entry: Entry<App, u8> = <App as Ledgers<u8>>::entry("EUR".into(), 4);
    assert_eq!((entry.currency.as_str(), entry.tag), ("EUR", 4));
}
