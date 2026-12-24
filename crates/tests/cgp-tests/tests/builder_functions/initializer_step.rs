//! An initializer step: `#[builder]` on a `#[cgp_fn]` without a receiver starts the build from
//! `HasBuilder::builder()` and inserts the function's value, so a chain starts from the context
//! type, as `App::init_config(text)`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::FinalizeBuild;
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub size: u32,
}

#[derive(Debug, PartialEq)]
pub struct Cache {
    pub capacity: u32,
}

// Shows: a trait `InitConfig: IsFieldBuilderStep<Symbol!("config")> + HasErrorType` with
//   `type Output` and
//   `fn init_config(__arg0__: &str) -> Result<Self::Output, <Self as HasErrorType>::Error>`
//   without a receiver; its impl requires `__Context__: ParseConfig + HasBuilder` and
//   `<__Context__ as HasBuilder>::Builder: BuildField<Symbol!("config"), Value = Config,
//   Output = __Output__>`, and its body calls
//   `<__Context__ as ParseConfig>::parse_config(__arg0__)`, applies `?`, then starts from
//   `HasBuilder::builder()` and inserts with `build_field`.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(HasErrorType.Error)]
    #[uses(CanRaiseError<String>)]
    #[builder(config => init_config)]
    pub fn parse_config(text: &str) -> Result<Config, Error> {
        let size = text
            .trim()
            .parse()
            .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;

        Ok(Config { size })
    }

    expand_parse_config(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `parse_config` operation.
        pub trait ParseConfig: HasErrorType {
            ///The `parse_config` operation.
            fn parse_config(text: &str) -> Result<Config, <Self as HasErrorType>::Error>;
        }
        impl<__Context__> ParseConfig for __Context__
        where
            Self: CanRaiseError<String>,
            Self: HasErrorType,
        {
            fn parse_config(text: &str) -> Result<Config, <Self as HasErrorType>::Error> {
                let size = text
                    .trim()
                    .parse()
                    .map_err(|_| Self::raise_error(format!("bad size in {text:?}")))?;
                Ok(Config { size })
            }
        }
        ///The builder step `init_config`, which inserts the value of `parse_config`.
        pub trait InitConfig: IsFieldBuilderStep<
                Symbol<
                    6,
                    Chars<'c', Chars<'o', Chars<'n', Chars<'f', Chars<'i', Chars<'g', Nil>>>>>>,
                >,
            > + HasErrorType {
            ///The partial record after this step.
            type Output;
            ///Runs `parse_config` and inserts its value into the record.
            fn init_config(
                __arg0__: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, __Output__> InitConfig for __Context__
        where
            Self: HasErrorType,
            __Context__: ParseConfig + HasBuilder,
            <__Context__ as HasBuilder>::Builder: BuildField<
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
            fn init_config(
                __arg0__: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let __value__ = <__Context__ as ParseConfig>::parse_config(__arg0__)?;
                let __context__ = <__Context__ as HasBuilder>::builder();
                ::core::result::Result::Ok(
                    <<__Context__ as HasBuilder>::Builder as BuildField<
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
#[builder(config => init_default_config)]
pub fn default_config() -> Config {
    Config { size: 1 }
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache {
        capacity: config.size * 8,
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
    pub cache: Cache,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
    }
}

// Property: for all text that parse_config accepts, App::init_config(text) returns what
//   App::builder() followed by the field step for parse_config's value returns, and a chain from it
//   builds the App the source functions specify.
// Relies on: the field step's property in field_step.
// Reaches: " 4" parses to a size of 4, so the initializer inserts the config for open_cache.
#[test]
fn fallible_initializer_starts_the_chain() {
    let app = App::init_config(" 4")
        .unwrap()
        .build_cache()
        .finalize_build();

    assert_eq!(
        app,
        App {
            config: Config { size: 4 },
            cache: Cache { capacity: 32 },
        },
    );
}

// Property: for all text that parse_config rejects, App::init_config returns its error unchanged.
// Reaches: "x" fails to parse.
#[test]
fn fallible_initializer_returns_the_source_error() {
    assert_eq!(
        App::init_config("x").err(),
        Some("bad size in \"x\"".to_owned()),
    );
}

// Property: a plain initializer inserts the source's value into an empty partial record.
// Reaches: default_config takes no input, so the chain always reaches build_cache.
#[test]
fn plain_initializer_starts_the_chain() {
    let app = App::init_default_config().build_cache().finalize_build();

    assert_eq!(
        app,
        App {
            config: Config { size: 1 },
            cache: Cache { capacity: 8 },
        },
    );
}

#[derive(Debug, PartialEq, BuildField)]
pub struct Settings {
    pub config: Config,
}

// Property: an initializer needs only HasBuilder. A record that derives BuildField alone, without
//   forwarded wiring, therefore takes one.
// Reaches: default_config reads nothing from the context.
#[test]
fn initializer_serves_a_build_field_record() {
    assert_eq!(
        Settings::init_default_config().finalize_build(),
        Settings {
            config: Config { size: 1 },
        },
    );
}
