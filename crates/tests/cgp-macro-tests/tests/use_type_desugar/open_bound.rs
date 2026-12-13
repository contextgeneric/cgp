//! An open import adds the pin `Context: Trait<Name = Alias<Context>>`, where the alias's path is
//! the trait's path with its last segment replaced by the type's own name.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use quote::quote;

use super::{predicate_text, predicates, transform};

// Property: for all open imports `Trait.{open Name [as Alias]} [in Ctx]`, the impl's predicate for
//   the spec is `Ctx: Trait<Args.., Name = P<Ctx, Args..>>`, where `P` is the trait's path with
//   its last segment replaced by `Name`, `Ctx` is the grounded context (`Self` without `in`), and
//   the spec's other imports keep their own forms.
// Inputs: a bare trait; a trait named by a path with a renamed import; `in` a named context and
//   `in` another import's alias, which grounding qualifies; a generic trait, whose own arguments
//   come before the binding and after the alias's context; and one list mixing open, pinned, and
//   plain imports.
#[test]
fn open_import_pins_the_type_to_the_alias() {
    let cases = [
        (
            quote!(Transfers.{open Amount}),
            vec![quote!(Self: Transfers<Amount = Amount<Self>>)],
        ),
        (
            quote!(ledger::Transfers.{open Amount as Money}),
            vec![quote!(Self: ledger::Transfers<Amount = ledger::Amount<Self>>)],
        ),
        (
            quote!(Transfers.{open Amount} in Bank),
            vec![quote!(Bank: Transfers<Amount = Amount<Bank>>)],
        ),
        (
            quote!(HasBank.Bank, Transfers.{open Amount} in Bank),
            vec![
                quote!(Self: HasBank),
                quote!(<Self as HasBank>::Bank: Transfers<Amount = Amount<<Self as HasBank>::Bank>>),
            ],
        ),
        (
            // The trait's argument also follows the context in the alias, as the author's decision
            // *Open imports* gives.
            quote!(Transfers<u8>.{open Amount}),
            vec![quote!(Self: Transfers<u8, Amount = Amount<Self, u8>>)],
        ),
        (
            quote!(Transfers.{open Amount, Outcome, Limit = (u8, u8)}),
            vec![quote!(Self: Transfers<Amount = Amount<Self>, Limit = (u8, u8)>)],
        ),
    ];

    for (specs, expected) in cases {
        let item_impl = transform(specs.clone(), quote!({}));
        let expected: Vec<String> = expected.into_iter().map(predicate_text).collect();
        assert_eq!(
            predicates(&item_impl),
            expected,
            "the predicates of `{specs}`"
        );
    }
}

// Property: for all open imports `Trait<L.., A..>.{open Name[<B..>] [as Alias]} [in Ctx]`, with
//   `L..` the trait path's lifetimes and `A..` its type and const arguments, the pin binds
//   `Name<B..>` to `P<L.., Ctx, A.., B..>`: the alias takes the trait path's lifetimes, then the
//   context, then the trait path's type and const arguments in order, then the open name's own
//   arguments, as the author's decisions *Open imports* and *The trait path's arguments* give:
//   `Tags<u8>.{open Tagged<V>}` pins `Tagged<Self, u8, V>`, and `Tags<'a, u8, 3>.{open Tag}`
//   pins `Tag<'a, Self, u8, 3>`.
// Inputs: the trait's arguments alone; the type's own alone, renamed; both; `in` another context;
//   an own argument that names another import, which grounding qualifies in the binding and in
//   the alias's arguments alike; an own lifetime, which the parser keeps, as the author's answer
//   gives, and which reaches the binding and the alias unchanged, whether it compiles being
//   rustc's verdict after expansion, as `cgp_modules/open_hand_written.rs` shows; and a trait path
//   with a lifetime and a const, whose lifetime leads the alias's arguments and whose const
//   follows the context.
#[test]
fn open_import_pins_the_alias_with_the_arguments() {
    let cases = [
        (
            quote!(Tags<u8, bool>.{open Tag}),
            vec![quote!(Self: Tags<u8, bool, Tag = Tag<Self, u8, bool>>)],
        ),
        (
            quote!(Tags.{open Tagged<V> as Bytes}),
            vec![quote!(Self: Tags<Tagged<V> = Tagged<Self, V>>)],
        ),
        (
            quote!(Tags<u8>.{open Tagged<V>}),
            vec![quote!(Self: Tags<u8, Tagged<V> = Tagged<Self, u8, V>>)],
        ),
        (
            quote!(Tags<u8>.{open Tag} in Other),
            vec![quote!(Other: Tags<u8, Tag = Tag<Other, u8>>)],
        ),
        (
            quote!(HasCurrencyType.Currency, Tags.{open Tagged<Currency>}),
            vec![
                quote!(Self: HasCurrencyType),
                quote!(Self: Tags<
                    Tagged<<Self as HasCurrencyType>::Currency> =
                        Tagged<Self, <Self as HasCurrencyType>::Currency>
                >),
            ],
        ),
        (
            quote!(Tags.{open Tagged<'static>}),
            vec![quote!(Self: Tags<Tagged<'static> = Tagged<Self, 'static>>)],
        ),
        (
            quote!(Tags<'a, u8, 3>.{open Tag}),
            vec![quote!(Self: Tags<'a, u8, 3, Tag = Tag<'a, Self, u8, 3>>)],
        ),
    ];

    for (specs, expected) in cases {
        let item_impl = transform(specs.clone(), quote!({}));
        let expected: Vec<String> = expected.into_iter().map(predicate_text).collect();
        assert_eq!(
            predicates(&item_impl),
            expected,
            "the predicates of `{specs}`"
        );
    }
}
