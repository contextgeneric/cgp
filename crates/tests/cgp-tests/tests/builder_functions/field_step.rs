//! A field step: `#[builder(config => build_config)]` on a `#[cgp_fn]` inserts the function's
//! success value into the `config` field of the partial record it consumes.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub name: String,
    pub size: u32,
}

#[derive(Debug, PartialEq)]
pub struct Database {
    pub url: String,
}

// Shows: beside `LoadConfig`, a trait
//   `BuildConfig: IsFieldBuilderStep<Symbol!("config")> + HasErrorType` with `type Output` and
//   `fn build_config(self, __arg0__: &str) -> Result<Self::Output, <Self as HasErrorType>::Error>`;
//   its impl requires `__Context__: LoadConfig` and
//   `__Context__: BuildField<Symbol!("config"), Value = Config, Output = __Output__>`, sets
//   `type Output = __Output__`, and its body calls `<__Context__ as LoadConfig>::load_config` with
//   `&__context__` and `__arg0__`, applies `?`, then `BuildField::build_field`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(HasErrorType.Error)]
    #[uses(CanRaiseError<String>)]
    #[builder(config => build_config)]
    pub fn load_config(&self, text: &str) -> Result<Config, Error> {
        let (name, size) = text
            .split_once(',')
            .ok_or_else(|| Self::raise_error(format!("no size in {text:?}")))?;
        let size = size
            .trim()
            .parse()
            .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;

        Ok(Config {
            name: name.trim().to_owned(),
            size,
        })
    }

    expand_load_config(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `load_config` operation.
        pub trait LoadConfig: HasErrorType {
            ///The `load_config` operation.
            fn load_config(&self, text: &str) -> Result<Config, <Self as HasErrorType>::Error>;
        }
        impl<__Context__> LoadConfig for __Context__
        where
            Self: CanRaiseError<String>,
            Self: HasErrorType,
        {
            fn load_config(&self, text: &str) -> Result<Config, <Self as HasErrorType>::Error> {
                let (name, size) = text
                    .split_once(',')
                    .ok_or_else(|| Self::raise_error(format!("no size in {text:?}")))?;
                let size = size
                    .trim()
                    .parse()
                    .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;
                Ok(Config {
                    name: name.trim().to_owned(),
                    size,
                })
            }
        }
        ///The builder step `build_config`, which inserts the value of `load_config`.
        pub trait BuildConfig: IsFieldBuilderStep<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
            > + HasErrorType {
            ///The partial record after this step.
            type Output;
            ///Runs `load_config` and inserts its value into the record.
            fn build_config(
                self,
                __arg0__: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, __Output__> BuildConfig for __Context__
        where
            Self: HasErrorType,
            __Context__: LoadConfig,
            __Context__: BuildField<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
                Value = Config,
                Output = __Output__,
            >,
        {
            ///The partial record after this step.
            type Output = __Output__;
            fn build_config(
                self,
                __arg0__: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let __context__ = self;
                let __value__ = <__Context__ as LoadConfig>::load_config(
                    &__context__,
                    __arg0__,
                )?;
                ::core::result::Result::Ok(
                    <__Context__ as BuildField<
                        Symbol<
                            6,
                            Chars<
                                'c',
                                Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>,
                            >,
                        >,
                    >>::build_field(__context__, ::core::marker::PhantomData, __value__),
                )
            }
        }
        "#);
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: format!("db://{}", config.name),
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
    }
}

// Property: for all text that load_config accepts, the chain of field steps from App::builder()
//   builds the App whose fields hold the values the source functions specify.
// Relies on: BuildField inserting a value and leaving the other fields alone (the
//   extensible_records tests), and the forwarding of App's wiring to its partial records.
// Reaches: "main, 4" parses, so build_config inserts the config. build_database then reads it.
#[test]
fn field_steps_build_the_record() {
    let app = App::builder()
        .build_config("main, 4")
        .unwrap()
        .build_database()
        .finalize_build();

    assert_eq!(
        app,
        App {
            config: Config {
                name: "main".to_owned(),
                size: 4,
            },
            database: Database {
                url: "db://main".to_owned(),
            },
        },
    );
}

// Property: for all text that load_config rejects, build_config returns the source's error
//   unchanged.
// Reaches: "main, x" splits but fails to parse its size, so the source returns its second error.
#[test]
fn field_step_returns_the_source_error() {
    let result = App::builder().build_config("main, x");

    assert_eq!(
        result.err(),
        Some("bad size in \"main, x\"".to_owned()),
        "the step returns load_config's error",
    );
}
