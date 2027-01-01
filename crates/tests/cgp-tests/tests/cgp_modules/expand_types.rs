//! The canonical expansion of a module's types: a struct over two abstract types becomes a hidden
//! item over them with an alias over the context, a struct without abstract types stays as
//! written, and a type alias becomes its alias over the context; each `pub` type is an associated
//! type of the module trait, set to its alias over `Self` or to itself.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_module;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_type]
pub trait HasQuantityType {
    type Quantity;
}

snapshot_cgp_module! {
    #[cgp_module]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    pub mod money {
        use super::{HasCurrencyType, HasQuantityType};

        /// An amount of money.
        pub struct Amount {
            pub currency: Currency,
            pub quantity: Quantity,
        }

        /// A marker without abstract types.
        pub struct Marker;

        /// A limit.
        pub type Limit = (Currency, Quantity);
    }

    // Shows: `Amount<Currency, Quantity>` stands in the hidden `money_types` and keeps the doc; the
    //   alias `Amount<Context>` names it over `<Context as HasCurrencyType>::Currency` and
    //   `<Context as HasQuantityType>::Quantity`; `Marker` stays as written, without an alias;
    //   `Limit<Context>` is the tuple over the projections; `Money` declares the three types, and
    //   its impl sets them to `Amount<Self>`, `Marker`, and `Limit<Self>`; the module is private,
    //   and `pub use money::*;` follows it.
    expand_module_types(output) {
        insta::assert_snapshot!(output, @"
        mod money {
            use super::{HasCurrencyType, HasQuantityType};
            #[doc(hidden)]
            pub mod money_types {
                #[allow(unused_imports)]
                use super::*;
                /// An amount of money.
                pub struct Amount<Currency, Quantity> {
                    pub currency: Currency,
                    pub quantity: Quantity,
                }
            }
            /// An amount of money.
            pub type Amount<Context> = money_types::Amount<
                <Context as HasCurrencyType>::Currency,
                <Context as HasQuantityType>::Quantity,
            >;
            /// A marker without abstract types.
            pub struct Marker;
            /// A limit.
            pub type Limit<Context> = (
                <Context as HasCurrencyType>::Currency,
                <Context as HasQuantityType>::Quantity,
            );
            ///The trait for the `money` module.
            pub trait Money: HasCurrencyType + HasQuantityType {
                /// An amount of money.
                type Amount;
                /// A marker without abstract types.
                type Marker;
                /// A limit.
                type Limit;
            }
            impl<__Context__> Money for __Context__
            where
                Self: HasCurrencyType,
                Self: HasQuantityType,
            {
                /// An amount of money.
                type Amount = Amount<Self>;
                /// A marker without abstract types.
                type Marker = Marker;
                /// A limit.
                type Limit = Limit<Self>;
            }
        }
        pub use money::*;
        ")
    }
}
