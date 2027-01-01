//! `#[use_type]` with an *open* import in a `#[cgp_fn]`:
//! `#[use_type(Outcomes.{open Amount, open Outcome, open Pair})]`.
//!
//! The `{open Amount}` form imports `Amount` as the plain form does and pins it to the module's
//! alias, `Self: Outcomes<Amount = Amount<Self>, ..>`, so the body builds, matches, and reads the
//! module's structs. It rewrites the struct literals, patterns, and variant paths that name an
//! opened type to reach the alias with its argument, and a tuple struct to the braces form. The
//! `#[cgp_module]` that declares the types is plain scaffolding; its expansion is pinned in the
//! `cgp_modules` target.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod outcomes {
    use super::HasCurrencyType;

    /// An amount of money.
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }

    /// What became of a transfer.
    pub enum Outcome {
        Done(Amount),
        Held { amount: Amount },
    }

    /// Two currencies.
    pub struct Pair(pub Currency, pub Currency);
}

// Shows: the impl's predicate pins all three opened types in one bound,
//   `Self: Outcomes<Amount = Amount<Self>, Outcome = Outcome<Self>, Pair = Pair<Self>>`; the
//   signature names each type as `<Self as Outcomes>::Name`; in the body, `Amount { .. }` becomes
//   `Amount::<Self> { .. }`, the variant paths `Outcome::<Self>::Held` and
//   `Outcome::<Self>::Done`, and the tuple struct's pattern and call the braces form
//   `Pair::<Self> { 0: .., 1: .. }`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(Outcomes.{open Amount, open Outcome, open Pair})]
    pub fn settle(&self, outcome: Outcome, pair: Pair) -> (Amount, Pair) {
        let Pair(first, second) = pair;
        match outcome {
            Outcome::Held { amount: Amount { currency, cents } } => {
                (Amount { currency, cents }, Pair(second, first))
            }
            Outcome::Done(amount) => (amount, Pair(first, second)),
        }
    }

    expand_settle(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `settle` operation.
        pub trait Settle: Outcomes {
            ///The `settle` operation.
            fn settle(
                &self,
                outcome: <Self as Outcomes>::Outcome,
                pair: <Self as Outcomes>::Pair,
            ) -> (<Self as Outcomes>::Amount, <Self as Outcomes>::Pair);
        }
        impl<__Context__> Settle for __Context__
        where
            Self: Outcomes<Amount = Amount<Self>, Outcome = Outcome<Self>, Pair = Pair<Self>>,
        {
            fn settle(
                &self,
                outcome: <Self as Outcomes>::Outcome,
                pair: <Self as Outcomes>::Pair,
            ) -> (<Self as Outcomes>::Amount, <Self as Outcomes>::Pair) {
                let Pair::<Self> { 0: first, 1: second } = pair;
                match outcome {
                    Outcome::<Self>::Held { amount: Amount::<Self> { currency, cents } } => {
                        (
                            Amount::<Self> { currency, cents },
                            Pair::<Self> {
                                0: second,
                                1: first,
                            },
                        )
                    }
                    Outcome::<Self>::Done(amount) => {
                        (
                            amount,
                            Pair::<Self> {
                                0: first,
                                1: second,
                            },
                        )
                    }
                }
            }
        }
        ")
    }
}
