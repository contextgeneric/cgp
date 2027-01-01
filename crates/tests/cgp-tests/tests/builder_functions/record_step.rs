//! A record step: `#[builder(.. => build_storage)]` on a `#[cgp_fn]` inserts every field of the
//! record the function returns with `CanBuildFrom`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub name: String,
}

#[derive(Debug, PartialEq)]
pub struct Database {
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub struct Cache {
    pub capacity: u32,
}

#[derive(CgpData)]
pub struct Storage {
    pub database: Database,
    pub cache: Cache,
}

// Shows: a trait `BuildStorage: IsRecordBuilderStep<Storage>` with `type Output` and
//   `fn build_storage(self) -> Self::Output`; its impl requires `__Context__: OpenStorage` and
//   `__Context__: CanBuildFrom<Storage, Output = __Output__>`, and its body calls
//   `<__Context__ as OpenStorage>::open_storage(&__context__)`, then `CanBuildFrom::build_from`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[builder(.. => build_storage)]
    pub fn open_storage(&self, #[implicit] config: &Config) -> Storage {
        Storage {
            database: Database {
                url: format!("db://{}", config.name),
            },
            cache: Cache { capacity: 16 },
        }
    }

    expand_open_storage(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `open_storage` operation.
        pub trait OpenStorage {
            ///The `open_storage` operation.
            fn open_storage(&self) -> Storage;
        }
        impl<__Context__> OpenStorage for __Context__
        where
            Self: HasField<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
                Value = Config,
            >,
        {
            fn open_storage(&self) -> Storage {
                let config: &Config = HasField::get_field(
                    self,
                    ::core::marker::PhantomData::<
                        Symbol<
                            6,
                            Chars<
                                'c',
                                Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>,
                            >,
                        >,
                    >,
                );
                Storage {
                    database: Database {
                        url: format!("db://{}", config.name),
                    },
                    cache: Cache { capacity: 16 },
                }
            }
        }
        ///The builder step `build_storage`, which inserts the value of `open_storage`.
        pub trait BuildStorage: IsRecordBuilderStep<Storage> {
            ///The partial record after this step.
            type Output;
            ///Runs `open_storage` and inserts its value into the record.
            fn build_storage(self) -> Self::Output;
        }
        impl<__Context__, __Output__> BuildStorage for __Context__
        where
            __Context__: OpenStorage,
            __Context__: CanBuildFrom<Storage, Output = __Output__>,
        {
            ///The partial record after this step.
            type Output = __Output__;
            fn build_storage(self) -> Self::Output {
                let __context__ = self;
                let __value__ = <__Context__ as OpenStorage>::open_storage(&__context__);
                <__Context__ as CanBuildFrom<Storage>>::build_from(__context__, __value__)
            }
        }
        "#);
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

// Property: for all partial records of App with `config` present and `database` and `cache`
//   absent, build_storage inserts both fields of the Storage that open_storage returns and keeps
//   `config`.
// Relies on: CanBuildFrom merging a record's fields (extensible_records' record_build_from).
// Reaches: the config step runs first, so open_storage can read `config`.
#[test]
fn record_step_inserts_every_field() {
    let app = App::builder()
        .build_field(
            core::marker::PhantomData::<Symbol!("config")>,
            Config {
                name: "main".to_owned(),
            },
        )
        .build_storage()
        .finalize_build();

    assert_eq!(
        app,
        App {
            config: Config {
                name: "main".to_owned(),
            },
            database: Database {
                url: "db://main".to_owned(),
            },
            cache: Cache { capacity: 16 },
        },
    );
}
