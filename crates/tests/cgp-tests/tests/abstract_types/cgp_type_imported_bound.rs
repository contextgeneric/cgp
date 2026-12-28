//! `#[cgp_type]` whose bound names an abstract type that `#[use_type]` imports.
//!
//! The snapshot shows the import in the bound of both generated impls, read from the context, over
//! the parameter that stands for the type.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md and
//! cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_type;

#[cgp_type]
pub trait HasDatabaseType {
    type Database;
}

pub trait TransactionOf<Database> {}

snapshot_cgp_type! {
    #[cgp_type]
    #[use_type(HasDatabaseType.Database)]
    pub trait HasTransactionType {
        type Transaction: TransactionOf<Database>;
    }

    expand_has_transaction_type(output, only: ["UseType", "WithProvider"]) {
        insta::assert_snapshot!(output, @"
        impl<__Type__, __Context__> TransactionTypeProvider<__Context__> for UseType<__Type__>
        where
            __Context__: HasDatabaseType,
            __Type__: TransactionOf<<__Context__ as HasDatabaseType>::Database>,
        {
            type Transaction = __Type__;
        }
        impl<
            __Type__,
            __Context__,
        > IsProviderFor<TransactionTypeProviderComponent, __Context__, ()> for UseType<__Type__>
        where
            __Context__: HasDatabaseType,
            __Type__: TransactionOf<<__Context__ as HasDatabaseType>::Database>,
        {}
        impl<__Provider__, __Type__, __Context__> TransactionTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
            __Context__: HasDatabaseType,
            __Type__: TransactionOf<<__Context__ as HasDatabaseType>::Database>,
            __Provider__: TypeProvider<
                __Context__,
                TransactionTypeProviderComponent,
                Type = __Type__,
            >,
        {
            type Transaction = __Type__;
        }
        impl<
            __Provider__,
            __Type__,
            __Context__,
        > IsProviderFor<TransactionTypeProviderComponent, __Context__, ()>
        for WithProvider<__Provider__>
        where
            __Context__: HasDatabaseType,
            __Type__: TransactionOf<<__Context__ as HasDatabaseType>::Database>,
            __Provider__: TypeProvider<
                __Context__,
                TransactionTypeProviderComponent,
                Type = __Type__,
            >,
        {}
        ");
    }
}

pub struct Postgres;

pub struct PostgresTransaction;

impl TransactionOf<Postgres> for PostgresTransaction {}

pub struct App;

delegate_components! {
    App {
        DatabaseTypeProviderComponent: UseType<Postgres>,
        TransactionTypeProviderComponent: UseType<PostgresTransaction>,
    }
}

check_components! {
    App {
        TransactionTypeProviderComponent,
    }
}
