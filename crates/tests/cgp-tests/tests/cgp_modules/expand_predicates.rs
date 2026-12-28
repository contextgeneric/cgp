//! The canonical expansion of a module's impl predicates: an implicit argument of a module type
//! and `#[bounds]` on that type put the type in the impl's `where` clause, where it reads as its
//! alias over `Self`, since `Self::Amount` there makes the impl depend on itself (`E0275`).
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_module;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

snapshot_cgp_module! {
    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod limits {
        use super::HasCurrencyType;

        /// An amount of money.
        #[bounds(Clone)]
        #[derive(Clone)]
        pub struct Amount {
            pub currency: Currency,
        }

        /// The context's limit.
        pub fn limit_of(&self, #[implicit] limit: &Amount) -> Amount {
            limit.clone()
        }
    }

    // Shows: `Limits` declares `type Amount: Clone` and sets it to `Amount<Self>`; the impl carries
    //   `Amount<Self>: Clone` and the implicit `HasField` bound with `Value = Amount<Self>`, never
    //   `Self::Amount`; the `let` binding of the implicit argument reads `&Self::Amount`.
    expand_module_predicates(output) {
        insta::assert_snapshot!(output, @"
        mod limits {
            use super::HasCurrencyType;
            #[doc(hidden)]
            pub mod limits_types {
                #[allow(unused_imports)]
                use super::*;
                /// An amount of money.
                #[derive(Clone)]
                pub struct Amount<Currency> {
                    pub currency: Currency,
                }
            }
            /// An amount of money.
            pub type Amount<Context> = limits_types::Amount<
                <Context as HasCurrencyType>::Currency,
            >;
            ///The trait for the `limits` module.
            pub trait Limits: HasCurrencyType {
                /// An amount of money.
                type Amount: Clone;
                /// The context's limit.
                fn limit_of(&self) -> Self::Amount;
            }
            impl<__Context__> Limits for __Context__
            where
                Self: HasField<
                    Symbol<5, Chars<'l', Chars<'i', Chars<'m', Chars<'i', Chars<'t', Nil>>>>>>,
                    Value = Amount<Self>,
                >,
                Self: HasCurrencyType,
                Amount<Self>: Clone,
            {
                /// An amount of money.
                type Amount = Amount<Self>;
                fn limit_of(&self) -> Self::Amount {
                    let limit: &Self::Amount = HasField::get_field(
                        self,
                        ::core::marker::PhantomData::<
                            Symbol<
                                5,
                                Chars<'l', Chars<'i', Chars<'m', Chars<'i', Chars<'t', Nil>>>>>,
                            >,
                        >,
                    );
                    limit.clone()
                }
            }
        }
        pub use limits::*;
        ")
    }
}
