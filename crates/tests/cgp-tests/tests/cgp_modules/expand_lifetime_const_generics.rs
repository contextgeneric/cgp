//! The canonical expansion of a module with lifetime and const `#[generics]`: every module type
//! takes the module's lifetime first and its const, declared with its type, after the context and
//! the type generics.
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
    #[generics('a, T, const N: usize = 3)]
    #[uses(HasCurrencyType<Currency: 'a>)]
    pub mod tags {
        use core::marker::PhantomData;

        use super::HasCurrencyType;

        /// A tag that borrows the context's currency.
        pub struct Tag {
            pub currency: &'a Currency,
            pub tag: T,
            pub codes: [u8; N],
        }

        /// A choice of a borrowed currency or the context.
        pub enum Choice {
            Borrowed(&'a Currency),
            Neither(PhantomData<(Self, T, [u8; N])>),
        }

        /// A tuple struct over the module's lifetime.
        pub struct Pair(pub &'a Currency, pub PhantomData<(Self, T, [u8; N])>);

        /// A type alias over the module's lifetime.
        pub type Priced = (&'a Currency, PhantomData<(Self, T, [u8; N])>);
    }

    // Shows: `tags_types::Tag<'a, Currency, T, const N: usize>` declares the module's lifetime
    //   first and `N` as a const after the type generic, and its alias is
    //   `Tag<'a, Context, T, const N: usize = 3>`, keeping `N`'s default; the inner `Choice` and
    //   `Pair` take `'a` first, then `__Context__`, the abstract type, `T`, and `const N: usize`,
    //   and their aliases put `'a` before `Context`; the type alias `Priced` becomes
    //   `Priced<'a, Context, T, const N: usize = 3>` over its body; the trait is
    //   `Tags<'a, T, const N: usize = 3>`, and its impl takes `'a, __Context__, T, const N: usize`
    //   without the default, carries the user's `HasCurrencyType<Currency: 'a>` bound, and sets
    //   each type to its alias over `'a, Self, T, N`.
    expand_lifetime_const_generics(output) {
        insta::assert_snapshot!(output, @"
        mod tags {
            use core::marker::PhantomData;
            use super::HasCurrencyType;
            #[doc(hidden)]
            pub mod tags_types {
                #[allow(unused_imports)]
                use super::*;
                /// A tag that borrows the context's currency.
                pub struct Tag<'a, Currency, T, const N: usize> {
                    pub currency: &'a Currency,
                    pub tag: T,
                    pub codes: [u8; N],
                }
                /// A choice of a borrowed currency or the context.
                pub enum Choice<'a, __Context__, Currency, T, const N: usize> {
                    Borrowed(&'a Currency),
                    Neither(PhantomData<(__Context__, T, [u8; N])>),
                }
                /// A tuple struct over the module's lifetime.
                pub struct Pair<'a, __Context__, Currency, T, const N: usize>(
                    pub &'a Currency,
                    pub PhantomData<(__Context__, T, [u8; N])>,
                );
            }
            /// A tag that borrows the context's currency.
            pub type Tag<'a, Context, T, const N: usize = 3> = tags_types::Tag<
                'a,
                <Context as HasCurrencyType>::Currency,
                T,
                N,
            >;
            /// A choice of a borrowed currency or the context.
            pub type Choice<'a, Context, T, const N: usize = 3> = tags_types::Choice<
                'a,
                Context,
                <Context as HasCurrencyType>::Currency,
                T,
                N,
            >;
            /// A tuple struct over the module's lifetime.
            pub type Pair<'a, Context, T, const N: usize = 3> = tags_types::Pair<
                'a,
                Context,
                <Context as HasCurrencyType>::Currency,
                T,
                N,
            >;
            /// A type alias over the module's lifetime.
            pub type Priced<'a, Context, T, const N: usize = 3> = (
                &'a <Context as HasCurrencyType>::Currency,
                PhantomData<(Context, T, [u8; N])>,
            );
            ///The trait for the `tags` module.
            pub trait Tags<'a, T, const N: usize = 3>: HasCurrencyType {
                /// A tag that borrows the context's currency.
                type Tag;
                /// A choice of a borrowed currency or the context.
                type Choice;
                /// A tuple struct over the module's lifetime.
                type Pair;
                /// A type alias over the module's lifetime.
                type Priced;
            }
            impl<'a, __Context__, T, const N: usize> Tags<'a, T, N> for __Context__
            where
                Self: HasCurrencyType<Currency: 'a>,
                Self: HasCurrencyType,
            {
                /// A tag that borrows the context's currency.
                type Tag = Tag<'a, Self, T, N>;
                /// A choice of a borrowed currency or the context.
                type Choice = Choice<'a, Self, T, N>;
                /// A tuple struct over the module's lifetime.
                type Pair = Pair<'a, Self, T, N>;
                /// A type alias over the module's lifetime.
                type Priced = Priced<'a, Self, T, N>;
            }
        }
        pub use tags::*;
        ");
    }
}
