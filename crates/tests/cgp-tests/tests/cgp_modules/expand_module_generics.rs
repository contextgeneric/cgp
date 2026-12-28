//! The canonical expansion of a generic module's types: every module type takes the context and
//! every `#[generics]` parameter, and `Self` in a type's body becomes the inner item's
//! `__Context__`.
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
    #[generics(T, U = u8)]
    pub mod tags {
        use core::marker::PhantomData;

        use super::HasCurrencyType;

        /// A tag priced in the context's currency.
        pub struct Tag {
            pub currency: Currency,
            pub tag: T,
            pub other: PhantomData<U>,
        }

        /// A wrapper that names the context.
        pub struct Wrapper {
            pub inner: T,
            pub context: PhantomData<(Self, U)>,
        }

        /// A marker, once a unit struct.
        pub struct Marker(pub PhantomData<(Self, T, U)>);
    }

    // Shows: in the hidden `tags_types`, `Tag<Currency, T, U>` takes the abstract type and both
    //   module generics, and its alias is `Tag<Context, T, U = u8>`; `Wrapper<__Context__, T, U>`
    //   and `Marker<__Context__, T, U>` take `__Context__` first, their bodies name it for `Self`,
    //   and their aliases pass `Context` for it; the trait is `Tags<T, U = u8>`, and its impl over
    //   `T, U` without the default sets each type to its alias over `Self, T, U`.
    expand_module_generics(output) {
        insta::assert_snapshot!(output, @"
        mod tags {
            use core::marker::PhantomData;
            use super::HasCurrencyType;
            #[doc(hidden)]
            pub mod tags_types {
                #[allow(unused_imports)]
                use super::*;
                /// A tag priced in the context's currency.
                pub struct Tag<Currency, T, U> {
                    pub currency: Currency,
                    pub tag: T,
                    pub other: PhantomData<U>,
                }
                /// A wrapper that names the context.
                pub struct Wrapper<__Context__, T, U> {
                    pub inner: T,
                    pub context: PhantomData<(__Context__, U)>,
                }
                /// A marker, once a unit struct.
                pub struct Marker<__Context__, T, U>(pub PhantomData<(__Context__, T, U)>);
            }
            /// A tag priced in the context's currency.
            pub type Tag<Context, T, U = u8> = tags_types::Tag<
                <Context as HasCurrencyType>::Currency,
                T,
                U,
            >;
            /// A wrapper that names the context.
            pub type Wrapper<Context, T, U = u8> = tags_types::Wrapper<Context, T, U>;
            /// A marker, once a unit struct.
            pub type Marker<Context, T, U = u8> = tags_types::Marker<Context, T, U>;
            ///The trait for the `tags` module.
            pub trait Tags<T, U = u8>: HasCurrencyType {
                /// A tag priced in the context's currency.
                type Tag;
                /// A wrapper that names the context.
                type Wrapper;
                /// A marker, once a unit struct.
                type Marker;
            }
            impl<__Context__, T, U> Tags<T, U> for __Context__
            where
                Self: HasCurrencyType,
            {
                /// A tag priced in the context's currency.
                type Tag = Tag<Self, T, U>;
                /// A wrapper that names the context.
                type Wrapper = Wrapper<Self, T, U>;
                /// A marker, once a unit struct.
                type Marker = Marker<Self, T, U>;
            }
        }
        pub use tags::*;
        ")
    }
}
