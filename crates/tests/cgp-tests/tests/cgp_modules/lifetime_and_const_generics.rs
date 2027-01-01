//! Lifetime and const `#[generics]` parameters reach the module types and functions that use
//! them: a field that borrows for `'a` and an array of `N` compile, where the macro once left `'a`
//! undeclared and declared `N` as a type; a type that borrows an abstract type for `'a` runs with
//! the user's outlives bound; every kind of module type, a private one with a lifetime of its own
//! included, takes the module's lifetimes first; a lifetime's bound reaches the traits and the
//! impls; and a `#[cgp_fn]` builds and reads a module type through an open import by the trait's
//! lifetime and const arguments.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics('a)]
pub mod views {
    use core::marker::PhantomData;

    /// A name borrowed for the module's lifetime.
    pub struct View {
        pub name: &'a str,
        pub context: PhantomData<Self>,
    }

    /// A view of `name`.
    pub fn view(name: &'a str) -> View {
        View {
            name,
            context: PhantomData,
        }
    }
}

#[cgp_module]
#[generics(const N: usize)]
pub mod code_lists {
    use core::marker::PhantomData;

    /// `N` codes.
    pub struct CodeList {
        pub bytes: [u8; N],
        pub context: PhantomData<Self>,
    }

    /// `N` zero codes.
    pub fn zeros() -> CodeList {
        CodeList {
            bytes: [0; N],
            context: PhantomData,
        }
    }
}

/// The module of the lifetime and const generics design's corner cases: a type that borrows an
/// abstract type for `'a`, one that leaves `'a` to `PhantomData`, an enum, a tuple struct, a type
/// alias, and a private type with a lifetime of its own, with public and private functions.
#[cgp_module]
#[generics('a, T: Clone, const N: usize = 3)]
#[use_type(HasCurrencyType.Currency)]
#[uses(HasCurrencyType<Currency: 'a>)]
pub mod tags {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    /// A tag that borrows the context's currency for `'a`, with `N` codes.
    pub struct Tag {
        pub currency: &'a Currency,
        pub tag: T,
        pub codes: [u8; N],
        pub context: PhantomData<Self>,
    }

    /// A marker that uses no lifetime, so it holds `PhantomData<&'a ()>`.
    pub struct Marker(pub PhantomData<(&'a (), Self, T)>);

    /// A choice between a borrowed currency and an owned tag.
    pub enum Choice {
        Borrowed(&'a Currency),
        Owned([T; N]),
        Neither(PhantomData<Self>),
    }

    /// A tuple struct over the module's lifetime.
    pub struct Pair(pub &'a Currency, pub T, pub PhantomData<(Self, [u8; N])>);

    /// A type alias over the module's lifetime.
    pub type Priced = (&'a Currency, PhantomData<(Self, T, [u8; N])>);

    /// A private type with a lifetime of its own beside the module's.
    struct Labeled<'b> {
        label: &'b str,
        tag: Tag,
    }

    /// A tag with `N` codes counting up from 1.
    pub fn make_tag(currency: &'a Currency, tag: T) -> Tag {
        let mut codes = [0; N];
        for (index, code) in codes.iter_mut().enumerate() {
            *code = index as u8 + 1;
        }
        Tag {
            currency,
            tag,
            codes,
            context: PhantomData,
        }
    }

    /// The sum of a tag's codes, through a private function over `N`.
    pub fn code_sum(tag: &Tag) -> u32 {
        Self::codes_of(tag).iter().map(|code| *code as u32).sum()
    }

    fn codes_of(tag: &Tag) -> [u8; N] {
        tag.codes
    }

    /// The label a private type borrows for its own lifetime, beside the tag it holds. The body
    /// builds `Labeled` in the impl, where the context is sized, so it needs no bound, as
    /// `private_self_types.rs` pins.
    pub fn label_of(label: &str, tag: Tag) -> (&str, Tag) {
        let labeled = Labeled { label, tag };
        Self::unlabel(labeled)
    }

    /// Takes `Labeled` apart. Its signature names `Labeled`, which names `Self` through `Tag`, so
    /// it needs `Self: Sized`, which the trait's methods do not assume (probe p49).
    fn unlabel<'b>(labeled: Labeled<'b>) -> (&'b str, Tag)
    where
        Self: Sized,
    {
        (labeled.label, labeled.tag)
    }

    /// The currency a choice borrows, if any.
    pub fn borrowed(choice: &Choice) -> Option<&'a Currency> {
        match choice {
            Choice::Borrowed(currency) => Some(*currency),
            _ => None,
        }
    }

    /// The pair of a currency and a tag.
    pub fn pair(currency: &'a Currency, tag: T) -> Pair {
        Pair(currency, tag, PhantomData)
    }

    /// The priced form of a currency.
    pub fn priced(currency: &'a Currency) -> Priced {
        (currency, PhantomData)
    }
}

/// A module whose second lifetime outlives the first.
#[cgp_module]
#[generics('a, 'b: 'a)]
pub mod spans {
    use core::marker::PhantomData;

    /// A short and a long borrow.
    pub struct Span {
        pub short: &'a str,
        pub long: &'b str,
        pub context: PhantomData<Self>,
    }

    /// The long borrow, shortened to `'a`, which needs `'b: 'a` on the impl.
    pub fn shortest(span: Span) -> &'a str {
        if span.short.len() < span.long.len() {
            span.short
        } else {
            span.long
        }
    }
}

/// A consumer that builds and reads `Tag` through an open import by a lifetime of its own.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Tags<'a, u8, 4>.{open Tag})]
#[uses(HasCurrencyType<Currency: 'a>)]
pub fn read_tag<'a>(&self, currency: &'a Currency) -> u8 {
    let tag = Tag {
        currency,
        tag: 7,
        codes: [1, 2, 3, 4],
        context: PhantomData,
    };
    let Tag { tag, .. } = tag;
    tag
}

/// A consumer that opens `Tag` at `'static`.
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Tags<'static, u8, 3>.{open Tag})]
#[uses(HasCurrencyType<Currency: 'static>)]
pub fn static_codes(&self, currency: &'static Currency) -> [u8; 3] {
    let Tag { codes, .. } = Tag {
        currency,
        tag: 0,
        codes: [4, 5, 6],
        context: PhantomData,
    };
    codes
}

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<String>,
    }
}

// Concern: a module type that borrows for a `#[generics]` lifetime left it undeclared on the
//   inner item (`E0261`), so the macro rejected lifetimes until the inner items declared them.
// Handled: every module type takes the module's lifetimes first, on its inner item and its alias.
// Property: for all `name: &'a str`, `<App as Views<'a>>::view(name).name == name`, and the alias
//   `View<'a, App>` names the associated type.
// Reaches: `view` builds the inner item through the struct expression the macro rewrites, and the
//   `let` names the alias with the module's lifetime first.
#[test]
fn a_module_lifetime_reaches_the_type_that_borrows_for_it() {
    let name = String::from("ledger");
    let view: View<'_, App> = <App as Views<'_>>::view(&name);
    assert_eq!(view.name, "ledger");
}

// Concern: a module type that holds `[u8; N]` for a `#[generics]` const got `N` declared as a type
//   parameter of its inner item, so the array length found no value `N` (`E0425`), and the macro
//   rejected consts until the inner items declared them as consts.
// Handled: the inner item and the alias declare `N` as `const N: usize`.
// Property: for all `N`, `<App as CodeLists<N>>::zeros().bytes == [0; N]`.
// Reaches: `zeros` builds the array of `N` in the inner item, under two values of `N`.
#[test]
fn a_module_const_reaches_the_type_that_holds_an_array_of_it() {
    let four: CodeList<App, 4> = <App as CodeLists<4>>::zeros();
    assert_eq!(four.bytes, [0; 4]);

    let none: CodeList<App, 0> = <App as CodeLists<0>>::zeros();
    assert_eq!(none.bytes, [0; 0]);
}

// Concern: a type that borrows an abstract type for a module lifetime makes the impl's associated
//   type need `<Self as HasCurrencyType>::Currency: 'a`, which the macro does not add (`E0309`).
// Handled: by the author's decision *Outlives bounds*, the user writes the bound, here as
//   `#[uses(HasCurrencyType<Currency: 'a>)]`, an associated-type bound on `Self`, which probe p47
//   found carries it onto the impl.
// Property: for all `currency` and `tag`, `make_tag(currency, tag)` borrows `currency`, holds
//   `tag`, and holds `N` codes counting up from 1, so `code_sum` is `N * (N + 1) / 2`; `N`
//   defaults to 3 on the trait and on the alias.
// Reaches: `Tags<'_, u8>` and `Tag<'_, App, u8>` take `N`'s default, `Tags<'_, u8, 5>` overrides
//   it, and `code_sum` calls the private `codes_of`, whose trait takes `'a` and `N` too.
#[test]
fn a_borrowed_abstract_type_runs_with_the_users_outlives_bound() {
    let usd = String::from("USD");

    let tag: Tag<'_, App, u8> = <App as Tags<'_, u8>>::make_tag(&usd, 9);
    assert_eq!(
        (tag.currency.as_str(), tag.tag, tag.codes),
        ("USD", 9, [1, 2, 3])
    );
    assert_eq!(<App as Tags<'_, u8>>::code_sum(&tag), 6);

    let five: Tag<'_, App, u8, 5> = <App as Tags<'_, u8, 5>>::make_tag(&usd, 1);
    assert_eq!(<App as Tags<'_, u8, 5>>::code_sum(&five), 15);
}

// Property: by the author's decisions *Every type of a generic module captures* and *Parameter
//   order*, every kind of module type takes the module's lifetime first: a marker that holds
//   `PhantomData<&'a ()>`, an enum, a tuple struct, a type alias, and a private type whose own
//   lifetime `'b` follows `'a`; each builds and reads back what it holds.
// Reaches: the aliases `Marker<'_, App, u8>`, `Choice<'_, App, u8>`, `Pair<'_, App, u8>`, and
//   `Priced<'_, App, u8>` name each type with `'a` first, and `label_of` builds the private
//   `Labeled<'b>` through its inner item and moves it through the private `unlabel`.
#[test]
fn every_kind_of_module_type_takes_the_module_lifetime_first() {
    let usd = String::from("USD");

    let _marker: Marker<'_, App, u8> = tags_types::Marker(PhantomData);

    let choice: Choice<'_, App, u8> = tags_types::Choice::Borrowed(&usd);
    assert_eq!(<App as Tags<'_, u8>>::borrowed(&choice), Some(&usd));
    let owned: Choice<'_, App, u8> = tags_types::Choice::Owned([1, 2, 3]);
    assert_eq!(<App as Tags<'_, u8>>::borrowed(&owned), None);

    let pair: Pair<'_, App, u8> = <App as Tags<'_, u8>>::pair(&usd, 2);
    assert_eq!((pair.0.as_str(), pair.1), ("USD", 2));

    let priced: Priced<'_, App, u8> = <App as Tags<'_, u8>>::priced(&usd);
    assert_eq!(priced.0, "USD");

    let label = String::from("price");
    let tag = <App as Tags<'_, u8>>::make_tag(&usd, 4);
    let (read, tag) = <App as Tags<'_, u8>>::label_of(&label, tag);
    assert_eq!((read, tag.tag), ("price", 4));
}

// Concern: a lifetime's bound in `#[generics]`, `'b: 'a`, must reach the impl, or a function that
//   returns a `'b` borrow as `'a` fails to borrow-check there.
// Handled: the traits and the impls take `#[generics]` with its bounds.
// Property: for all spans, `shortest` returns the shorter of the two borrows, at `'a`.
// Reaches: the first span's `short` is the shorter, so `shortest` returns it; the second span's
//   `long` is the shorter, so `shortest` returns `span.long`, a `'b` borrow, as `&'a str`.
#[test]
fn a_lifetime_bound_reaches_the_traits_and_the_impls() {
    let long = String::from("a long borrow");
    let short = String::from("short");
    let span: Span<'_, '_, App> = spans_types::Span {
        short: &short,
        long: &long,
        context: PhantomData,
    };
    assert_eq!(<App as Spans<'_, '_>>::shortest(span), "short");

    let span: Span<'_, '_, App> = spans_types::Span {
        short: &long,
        long: &short,
        context: PhantomData,
    };
    assert_eq!(<App as Spans<'_, '_>>::shortest(span), "short");
}

// Property: by the author's decision *The trait path's arguments*, `Tags<'a, u8, 4>.{open Tag}`
//   pins `Tag<'a, Self, u8, 4>`, so a consumer builds the struct and reads its fields; the
//   consumer names `'a` as a lifetime of its function or as `'static`, the two forms probe p48
//   found to compile, and writes its own outlives bound, as the decision *Outlives bounds* gives.
// Reaches: `read_tag` builds `Tag` with a struct expression and reads it with a pattern, which the
//   open import rewrites to the alias over `'a, Self, u8, 4`; `4` differs from `N`'s default, so
//   an alias that dropped the trait path's const would take `3` and fail to build.
#[test]
fn an_open_import_by_the_trait_lifetime_and_const_builds_the_struct() {
    let usd = String::from("USD");
    assert_eq!(App.read_tag(&usd), 7);

    let leaked: &'static String = Box::leak(Box::new(String::from("EUR")));
    assert_eq!(App.static_codes(leaked), [4, 5, 6]);
}
