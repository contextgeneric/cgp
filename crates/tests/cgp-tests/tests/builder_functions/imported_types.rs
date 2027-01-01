//! A builder step's source may return a type that `#[use_type]` imports. The bound that inserts the
//! value names the type through its trait, as `<Self as HasDbType>::Db`. A composite's bound does
//! the same for an imported type that `#[use_builder]` names in a step's arguments.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[cgp_type]
pub trait HasDbType {
    type Db;
}

#[cgp_type]
pub trait HasStorageType {
    type Storage;
}

#[cgp_component(DbOpener)]
#[use_type(HasDbType.Db)]
pub trait CanOpenDb {
    fn open_db(url: &str) -> Db;
}

#[cgp_component(StorageOpener)]
#[use_type(HasStorageType.Storage)]
pub trait CanOpenStorage {
    fn open_storage() -> Storage;
}

#[derive(Debug, PartialEq)]
pub struct Postgres(pub String);

#[derive(CgpData)]
pub struct LocalStorage {
    pub cache: u32,
    pub queue: u64,
}

/// Shares its name with the import `HasStorageType.Storage`. No context wires this struct as its
/// storage.
#[allow(dead_code)]
pub struct Storage;

#[cgp_impl(new OpenPostgres)]
#[use_type(HasDbType.{Db = Postgres})]
impl DbOpener {
    fn open_db(url: &str) -> Db {
        Postgres(url.to_owned())
    }
}

#[cgp_impl(new OpenLocalStorage)]
#[use_type(HasStorageType.{Storage = LocalStorage})]
impl StorageOpener {
    fn open_storage() -> Storage {
        LocalStorage { cache: 1, queue: 2 }
    }
}

// Shows: the impl of `BuildDb` requires
//   `BuildField<Symbol!("db"), Value = <Self as HasDbType>::Db, Output = __Output__>`. The source
//   returns `Result<Db, Error>`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[uses(CanOpenDb)]
    #[use_type(HasDbType.Db, HasErrorType.Error)]
    #[builder(db => build_db)]
    pub fn connect_db(&self) -> Result<Db, Error> {
        Ok(Self::open_db("main"))
    }

    expand_connect_db(output, only: ["BuildDb"]) {
        insta::assert_snapshot!(output, @"
        ///The builder step `build_db`, which inserts the value of `connect_db`.
        pub trait BuildDb: IsFieldBuilderStep<
                Symbol<2, Chars<'d', Chars<'b', Nil>>>,
            > + HasDbType + HasErrorType {
            ///The partial record after this step.
            type Output;
            ///Runs `connect_db` and inserts its value into the record.
            fn build_db(self) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, __Output__> BuildDb for __Context__
        where
            Self: HasDbType,
            Self: HasErrorType,
            __Context__: ConnectDb,
            __Context__: BuildField<
                Symbol<2, Chars<'d', Chars<'b', Nil>>>,
                Value = <Self as HasDbType>::Db,
                Output = __Output__,
            >,
        {
            ///The partial record after this step.
            type Output = __Output__;
            fn build_db(self) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let __context__ = self;
                let __value__ = <__Context__ as ConnectDb>::connect_db(&__context__)?;
                ::core::result::Result::Ok(
                    <__Context__ as BuildField<
                        Symbol<2, Chars<'d', Chars<'b', Nil>>>,
                    >>::build_field(__context__, ::core::marker::PhantomData, __value__),
                )
            }
        }
        ");
    }
}

#[cgp_fn]
#[uses(CanOpenDb)]
#[use_type(HasDbType.Db)]
#[builder(replicas => init_replicas)]
pub fn open_replicas() -> Vec<Db> {
    vec![Self::open_db("east"), Self::open_db("west")]
}

#[cgp_fn]
#[uses(CanOpenStorage)]
#[use_type(HasStorageType.Storage)]
#[builder(.. => build_storage)]
pub fn open_any_storage(&self) -> Storage {
    Self::open_storage()
}

#[derive(CgpData)]
pub struct App {
    pub replicas: Vec<Postgres>,
    pub db: Postgres,
    pub cache: u32,
    pub queue: u64,
}

delegate_components! {
    App {
        DbTypeProviderComponent: UseType<Postgres>,
        StorageTypeProviderComponent: UseType<LocalStorage>,
        ErrorTypeProviderComponent: UseType<String>,
        DbOpenerComponent: OpenPostgres,
        StorageOpenerComponent: OpenLocalStorage,
    }
}

// Property: each of an initializer, a field step, and a record step inserts the value that its
//   source returns. The source names the value's type by an import, and the record's fields have
//   the type that the wiring gives.
// Relies on: the steps' properties in initializer_step, field_step, and record_step.
// Reaches: the initializer's source returns the import inside a `Vec`, and the field step's source
//   returns it inside a `Result`.
// Concern: a bare `Storage` left in the record step's bound would name the struct of that name in
//   scope, and not the context's storage.
// Handled: the bound names `<Self as HasStorageType>::Storage`, which App wires to LocalStorage.
#[test]
fn steps_insert_values_of_imported_types() {
    let app = App::init_replicas()
        .build_db()
        .unwrap()
        .build_storage()
        .finalize_build();

    assert_eq!(
        app.replicas,
        [Postgres("east".to_owned()), Postgres("west".to_owned())],
    );
    assert_eq!(app.db, Postgres("main".to_owned()));
    assert_eq!((app.cache, app.queue), (1, 2));
}

// A step whose type is imported `in` a context other than the one being built.
pub mod foreign_context {
    use super::*;

    pub trait CanTakeDb: HasDbType {
        fn into_db(self) -> Self::Db;
    }

    /// A source of a database, separate from the context being built.
    pub struct Pool;

    impl HasDbType for Pool {
        type Db = Postgres;
    }

    impl CanTakeDb for Pool {
        fn into_db(self) -> Postgres {
            Postgres("pool".to_owned())
        }
    }

    #[cgp_fn]
    #[use_type(HasDbType.Db in Source)]
    #[builder(db => take_db)]
    pub fn open_source_db<Source>(&self, source: Source) -> Db
    where
        Source: CanTakeDb,
    {
        source.into_db()
    }

    /// A record without any wiring.
    #[derive(CgpData)]
    pub struct Unwired {
        pub db: Postgres,
    }

    // Property: a type imported `in` another context is that context's type in the step's bound, so
    //   the record does not need a type of its own.
    // Reaches: Unwired does not implement HasDbType, and Pool's database is a Postgres.
    #[test]
    fn step_inserts_a_type_of_another_context() {
        let record = Unwired::builder().take_db(Pool).finalize_build();

        assert_eq!(record.db, Postgres("pool".to_owned()));
    }
}

// Steps of a module that imports a type, and of a function that opens a module type.
pub mod module_imports {
    use super::*;

    #[cgp_module]
    #[uses(CanOpenDb)]
    #[use_type(HasDbType.Db)]
    pub mod mirrors {
        use super::{CanOpenDb, HasDbType};

        pub struct Mirror {
            pub db: Db,
        }

        #[builder(db => build_mirror_db)]
        pub fn open_mirror_db(&self) -> Db {
            Self::open_db("mirror")
        }

        pub fn new_mirror(db: Db) -> Mirror {
            Mirror { db }
        }
    }

    #[cgp_fn]
    #[uses(CanOpenDb)]
    #[use_type(Mirrors.{open Mirror})]
    #[builder(mirror => build_mirror)]
    pub fn open_mirror(&self) -> Mirror {
        Self::new_mirror(Self::open_db("mirror"))
    }

    #[derive(CgpData)]
    pub struct Backup {
        pub db: Postgres,
    }

    #[derive(CgpData)]
    pub struct Node {
        pub mirror: Mirror<Node>,
    }

    delegate_components! {
        Backup {
            DbTypeProviderComponent: UseType<Postgres>,
            DbOpenerComponent: OpenPostgres,
        }
    }

    delegate_components! {
        Node {
            DbTypeProviderComponent: UseType<Postgres>,
            DbOpenerComponent: OpenPostgres,
        }
    }

    // Property: a `#[cgp_module]` step inserts a value of a type that the module imports.
    // Relies on: the module step's property in module_step.
    #[test]
    fn module_step_inserts_a_value_of_an_imported_type() {
        let backup = Backup::builder().build_mirror_db().finalize_build();

        assert_eq!(backup.db, Postgres("mirror".to_owned()));
    }

    // Property: a step inserts a module type that its source imports with `open`, into a field that
    //   names the type by the module's alias.
    #[test]
    fn step_inserts_a_value_of_an_open_import() {
        let node = Node::builder().build_mirror().finalize_build();

        assert_eq!(node.mirror.db, Postgres("mirror".to_owned()));
    }
}

// A composite that names an imported type in a step's type arguments.
pub mod composite_arguments {
    use super::*;

    #[cgp_fn]
    #[builder(db => put_db)]
    pub fn pass_db<Value>(&self, value: Value) -> Value {
        value
    }

    #[cgp_builder]
    #[use_type(HasDbType.Db)]
    #[use_builder(PutDb<Db> => Built)]
    pub fn put_any_db(self, db: Db) -> Built {
        self.put_db(db)
    }

    #[derive(CgpData)]
    pub struct Given {
        pub db: Postgres,
    }

    delegate_components! {
        Given {
            DbTypeProviderComponent: UseType<Postgres>,
        }
    }

    // Property: a composite may name an imported type in a step's type arguments, as `PutDb<Db>`.
    // Relies on: the composite's property in composite_chain.
    #[test]
    fn composite_names_an_imported_type_in_a_step() {
        let given = Given::builder()
            .put_any_db(Postgres("given".to_owned()))
            .finalize_build();

        assert_eq!(given.db, Postgres("given".to_owned()));
    }
}
