//! `OpenModuleTypes` rewrites each form its rewrite table lists, and leaves every other path to
//! `SubstituteAbstractTypes`, which still qualifies the opened names in type positions.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use quote::quote;

use super::{block_text, body_text, transform};

/// Checks that `#[use_type(Transfers.{open Amount, open Outcome, open Pair})]` turns `written` into
/// `expected`.
#[track_caller]
fn check_open(written: proc_macro2::TokenStream, expected: proc_macro2::TokenStream) {
    let item_impl = transform(
        quote!(Transfers.{open Amount, open Outcome, open Pair}),
        quote!({ #written }),
    );
    assert_eq!(
        body_text(&item_impl),
        block_text(quote!({ #expected })),
        "the rewrite of `{written}`"
    );
}

// Property: for all expressions and patterns whose first segment is an opened alias, the struct
//   forms take the alias with its argument, `Amount::<Self> { .. }`, a path of two or more
//   segments takes it on its first segment, and a single-segment tuple struct's call or pattern
//   becomes the braces form with its fields numbered from 0; a trailing `..` stays as the struct
//   pattern's rest.
// Inputs: one case per row of the rewrite table in an expression and in a pattern, struct, tuple,
//   and unit variants, and a pattern nested in another.
#[test]
fn open_import_rewrites_each_written_form() {
    let cases = [
        (
            quote!(Amount { quantity: 1 };),
            quote!(Amount::<Self> { quantity: 1 };),
        ),
        (
            quote!(let Amount { quantity } = a;),
            quote!(let Amount::<Self> { quantity } = a;),
        ),
        (
            quote!(Outcome::Held { reason: r };),
            quote!(Outcome::<Self>::Held { reason: r };),
        ),
        (
            quote!(match o { Outcome::Held { .. } => 1, Outcome::Done(x) => 2, Outcome::Empty => 3 };),
            quote!(match o {
                Outcome::<Self>::Held { .. } => 1,
                Outcome::<Self>::Done(x) => 2,
                Outcome::<Self>::Empty => 3
            };),
        ),
        (quote!(Outcome::Done(x);), quote!(Outcome::<Self>::Done(x);)),
        (quote!(Outcome::Empty;), quote!(Outcome::<Self>::Empty;)),
        (quote!(Pair(a, b);), quote!(Pair::<Self> { 0: a, 1: b };)),
        (
            quote!(let Pair(a, b) = p;),
            quote!(let Pair::<Self> { 0: a, 1: b } = p;),
        ),
        (
            quote!(let Pair(a, ..) = p;),
            quote!(let Pair::<Self> { 0: a, .. } = p;),
        ),
        (
            quote!(let Outcome::Held { amount: Amount { quantity, .. }, .. } = o;),
            quote!(let Outcome::<Self>::Held { amount: Amount::<Self> { quantity, .. }, .. } = o;),
        ),
    ];

    for (written, expected) in cases {
        check_open(written, expected);
    }
}

// Property: for all opened names, a form the rewrite table does not list keeps its written path,
//   and a type position still takes the qualified projection.
// Concern: a `..` before another element of a tuple pattern leaves the later fields' indices
//   unknown, since the struct's arity is in another item.
// Handled: the visitor leaves such a pattern as written, for rustc to report.
// Inputs: a single-segment value, a `..` before another element, a macro body, an already
//   argumented path, and a `let` annotation.
#[test]
fn open_import_leaves_other_forms_as_written() {
    let cases = [
        (quote!(Amount;), quote!(Amount;)),
        (quote!(let Pair(.., b) = p;), quote!(let Pair(.., b) = p;)),
        (
            quote!(vec![Amount { quantity: 1 }];),
            quote!(vec![Amount { quantity: 1 }];),
        ),
        (
            quote!(Amount::<Ctx> { quantity: 1 };),
            quote!(Amount::<Ctx> { quantity: 1 };),
        ),
        (
            quote!(let a: Amount = b;),
            quote!(let a: <Self as Transfers>::Amount = b;),
        ),
    ];

    for (written, expected) in cases {
        check_open(written, expected);
    }
}

// Property: for all open imports with a renamed alias or a trait named by a path, the rewrite
//   names the module's alias by its own name at the trait's path, and with the import's context.
// Inputs: a renamed import through a path, an import `in` another context, and one `in` another
//   import's alias, which grounding qualifies.
#[test]
fn open_import_names_the_alias_at_the_trait_path() {
    let renamed = transform(
        quote!(ledger::Transfers.{open Amount as Money}),
        quote!({
            let Money { quantity } = Money { quantity: 1 };
        }),
    );
    assert_eq!(
        body_text(&renamed),
        block_text(quote!({
            let ledger::Amount::<Self> { quantity } = ledger::Amount::<Self> { quantity: 1 };
        })),
        "a renamed import names the alias at the trait's path"
    );

    let foreign = transform(
        quote!(Transfers.{open Amount} in Bank),
        quote!({ Amount { quantity: 1 } }),
    );
    assert_eq!(
        body_text(&foreign),
        block_text(quote!({ Amount::<Bank> { quantity: 1 } })),
        "an import in another context takes that context"
    );

    // Concern: a context that names another import must reach the alias as its projection, or the
    //   argument would name the bare alias, which resolves to nothing.
    // Handled: the visitor takes the grounded specs, and `SubstituteAbstractTypes`, which runs
    //   after it, would qualify a bare alias left in the argument as well.
    let grounded = transform(
        quote!(HasBank.Bank, Transfers.{open Amount} in Bank),
        quote!({ Amount { quantity: 1 } }),
    );
    assert_eq!(
        body_text(&grounded),
        block_text(quote!({
            Amount::<<Self as HasBank>::Bank> { quantity: 1 }
        })),
        "an import in another import's context takes its projection"
    );
}

// Property: a plain import keeps today's rewrite of a multi-segment expression path, so the open
//   rewrite changes nothing without `open`.
// Inputs: the same variant path under a plain import and under an open one.
#[test]
fn plain_import_keeps_the_qualified_expression_path() {
    let plain = transform(quote!(Transfers.Outcome), quote!({ Outcome::Empty }));
    assert_eq!(
        body_text(&plain),
        block_text(quote!({ <<Self as Transfers>::Outcome>::Empty })),
        "a plain import qualifies the variant path"
    );

    let open = transform(quote!(Transfers.{open Outcome}), quote!({ Outcome::Empty }));
    assert_eq!(
        body_text(&open),
        block_text(quote!({ Outcome::<Self>::Empty })),
        "an open import names the alias instead"
    );
}

// Property: for all open imports with arguments, the expression and pattern forms take the alias
//   with the trait path's lifetimes, the context, the trait path's type and const arguments, then
//   the open name's own arguments, and a type position takes the projection with the open name's
//   own arguments, as the author's decisions *Open imports* and *The trait path's arguments* order
//   them.
// Inputs: a struct expression and a variant pattern under the trait's arguments; a struct
//   expression, a pattern, and a `let` annotation under both kinds, renamed; and a struct
//   expression under a trait path with a lifetime and a const, whose turbofish holds both, the
//   const after the context. `syn` prints a lifetime argument first wherever the list holds it, so
//   the lifetime's place rests on that printing rather than on this test.
#[test]
fn open_import_with_arguments_rewrites_each_form() {
    let by_trait = transform(
        quote!(Tags<u8, bool>.{open Tag, open Mark}),
        quote!({
            let tag = Tag { tag: 1 };
            match mark {
                Mark::Done(x) => x,
                Mark::Empty => 0,
            }
        }),
    );
    assert_eq!(
        body_text(&by_trait),
        block_text(quote!({
            let tag = Tag::<Self, u8, bool> { tag: 1 };
            match mark {
                Mark::<Self, u8, bool>::Done(x) => x,
                Mark::<Self, u8, bool>::Empty => 0,
            }
        })),
        "the trait's arguments follow the context"
    );

    let own = transform(
        quote!(Tags<u8>.{open Tagged<V> as Bytes}),
        quote!({
            let bytes: Bytes = Bytes { value: v };
            let Bytes { value } = bytes;
        }),
    );
    assert_eq!(
        body_text(&own),
        block_text(quote!({
            let bytes: <Self as Tags<u8>>::Tagged<V> = Tagged::<Self, u8, V> { value: v };
            let Tagged::<Self, u8, V> { value } = bytes;
        })),
        "the type's own arguments follow the trait's"
    );

    let lifetime_and_const = transform(
        quote!(Tags<'a, u8, 3>.{open Tag}),
        quote!({ Tag { tag: 1 } }),
    );
    assert_eq!(
        body_text(&lifetime_and_const),
        block_text(quote!({ Tag::<'a, Self, u8, 3> { tag: 1 } })),
        "the trait path's lifetime and const reach the turbofish, the const after the context"
    );
}
