//! Open imports of a generic module's types: by the trait's arguments, by a generic associated
//! type's own arguments, by a `#[generics]` default the alias fills, and `in` another context.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(T = u8)]
pub mod tags {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    /// A tag with its currency.
    pub struct Tag {
        pub currency: Currency,
        pub tag: T,
    }

    /// A mark that holds a tag or names the context.
    pub enum Mark {
        Tagged { tag: T },
        Plain(PhantomData<Self>),
    }

    /// A currency beside a tag, as a tuple struct.
    pub struct Pair(pub Currency, pub T);

    /// A tagged value of any type.
    pub struct Tagged<V> {
        pub currency: Currency,
        pub tag: T,
        pub value: V,
    }
}

/// Moves a tag into a pair through the mark, under the trait's argument.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Tags<u16>.{open Tag, open Mark, open Pair})]
pub fn retag(&self, tag: Tag, extra: u16) -> Pair {
    let Tag { currency, tag } = tag;
    match (Mark::Tagged { tag }) {
        Mark::Tagged { tag } => Pair(currency, tag + extra),
        Mark::Plain(_) => Pair(currency, 0),
    }
}

/// Builds a tag whose `#[generics]` argument the trait's and the alias's defaults fill.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Tags.{open Tag})]
pub fn default_tag(&self, currency: Currency) -> Tag {
    Tag { currency, tag: 7 }
}

/// Tags a value of the consumer's own type, through the generic associated type renamed.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Tags<u16>.{open Tagged<V> as Wide})]
pub fn widen<V>(&self, currency: Currency, value: V) -> Wide {
    Wide {
        currency,
        tag: 1,
        value,
    }
}

/// The treasury, another context with its own currency.
pub struct Treasury;

/// Builds a tag over the treasury's currency.
#[cgp_fn]
#[use_type(Tags<u16>.{open Tag as TreasuryTag} in Treasury)]
pub fn treasury_tag(&self, tag: u16) -> TreasuryTag {
    TreasuryTag {
        currency: "TREASURY".to_owned(),
        tag,
    }
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    Treasury {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Property: for all open imports of a generic module's types, the pin names the alias with the
//   context, the trait's arguments, then the type's own, so a consumer builds, matches, and reads
//   the struct, the enum, the tuple struct, and the generic associated type, as the author's
//   decisions *Open imports* and *Every type of a generic module captures* give.
// Relies on: `open_alias_path`'s arguments, which `use_type_desugar`'s `open_bound` and
//   `open_rewrite` check, and the capture rule, which gives every type of the module `T`.
// Reaches: each consumer's struct expression or pattern names a type of a module with
//   `#[generics]`, whose alias takes the trait's arguments after the context, which a pin over the
//   context alone would miss (`E0107`);
//   `default_tag` omits the trait's argument, so its pin reaches the alias's `#[generics]` default.
#[test]
fn open_imports_reach_a_generic_modules_types() {
    let app = App;

    let tag = Tag::<App, u16> {
        currency: "EUR".to_owned(),
        tag: 2,
    };
    let pair: Pair<App, u16> = app.retag(tag, 3);
    let (currency, tag) = (pair.0, pair.1);
    assert_eq!((currency.as_str(), tag), ("EUR", 5));

    let defaulted: Tag<App> = app.default_tag("USD".to_owned());
    assert_eq!((defaulted.currency.as_str(), defaulted.tag), ("USD", 7));

    let wide: Tagged<App, u16, bool> = app.widen("GBP".to_owned(), true);
    assert_eq!(
        (wide.currency.as_str(), wide.tag, wide.value),
        ("GBP", 1, true)
    );

    let treasury: Tag<Treasury, u16> = app.treasury_tag(9);
    assert_eq!((treasury.currency.as_str(), treasury.tag), ("TREASURY", 9));

    let _plain = Mark::<App, u16>::Plain(PhantomData);
}
