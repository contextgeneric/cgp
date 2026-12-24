//! A branching composite: each `#[use_builder]` declares one chain, and every chain's last output
//! binds the one `Output` parameter. The body chooses a chain at runtime. Chains may differ in
//! length and in their intermediate outputs when they build the same fields, and chains that start
//! with the same unnamed step share its output.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_builder.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_builder;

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
    pub name: String,
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Storage {
    pub config: Config,
    pub database: Database,
}

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<String>)]
#[builder(config => build_config)]
pub fn load_config(&self, text: &str) -> Result<Config, Error> {
    if text.is_empty() {
        return Err(Self::raise_error("an empty config".to_owned()));
    }

    Ok(Config {
        name: text.to_owned(),
    })
}

#[cgp_fn]
#[builder(config => build_default_config)]
pub fn default_config(&self) -> Config {
    Config {
        name: "default".to_owned(),
    }
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: format!("db://{}", config.name),
    }
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache {
        name: format!("cache-{}", config.name),
    }
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self, name: &str) -> Storage {
    Storage {
        config: Config {
            name: name.to_owned(),
        },
        database: Database {
            url: format!("db://{name}"),
        },
    }
}

// Shows: an impl whose parameters are `WithConfig`, `__Chain0Step1__`, `Built`, and
//   `__Chain1Step1__`, each once; the predicates `Self: BuildConfig<Output = WithConfig>` once for
//   the two chains, then `WithConfig: BuildDatabase<Output = __Chain0Step1__>`,
//   `__Chain0Step1__: BuildCache<Output = Built>`,
//   `WithConfig: BuildCache<Output = __Chain1Step1__>`, and
//   `__Chain1Step1__: BuildDatabase<Output = Built>`; one `HasErrorType<Error = ...>` bound per
//   parameter; and `type Output = Built`.
snapshot_cgp_builder! {
    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(BuildConfig => WithConfig, BuildDatabase, BuildCache => Built)]
    #[use_builder(BuildConfig => WithConfig, BuildCache, BuildDatabase => Built)]
    pub fn build_in_either_order(self, text: &str, database_first: bool) -> Result<Built, Error> {
        let with_config: WithConfig = self.build_config(text)?;

        if database_first {
            Ok(with_config.build_database().build_cache())
        } else {
            Ok(with_config.build_cache().build_database())
        }
    }

    expand_build_in_either_order(output) {
        insta::assert_snapshot!(output, @"
        ///The composite builder `build_in_either_order`, which chains builder steps.
        pub trait BuildInEitherOrder: IsCompositeBuilderStep + HasErrorType {
            ///The record after the composite's steps.
            type Output;
            ///The `build_in_either_order` composite builder step.
            fn build_in_either_order(
                self,
                text: &str,
                database_first: bool,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, WithConfig, __Chain0Step1__, Built, __Chain1Step1__> BuildInEitherOrder
        for __Context__
        where
            Self: HasErrorType,
            Self: BuildConfig<Output = WithConfig>,
            WithConfig: BuildDatabase<Output = __Chain0Step1__>,
            __Chain0Step1__: BuildCache<Output = Built>,
            WithConfig: BuildCache<Output = __Chain1Step1__>,
            __Chain1Step1__: BuildDatabase<Output = Built>,
            WithConfig: HasErrorType<Error = <Self as HasErrorType>::Error>,
            __Chain0Step1__: HasErrorType<Error = <Self as HasErrorType>::Error>,
            Built: HasErrorType<Error = <Self as HasErrorType>::Error>,
            __Chain1Step1__: HasErrorType<Error = <Self as HasErrorType>::Error>,
        {
            ///The record after the composite's steps.
            type Output = Built;
            fn build_in_either_order(
                self,
                text: &str,
                database_first: bool,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let with_config: WithConfig = self.build_config(text)?;
                if database_first {
                    Ok(with_config.build_database().build_cache())
                } else {
                    Ok(with_config.build_cache().build_database())
                }
            }
        }
        ");
    }
}

#[derive(Debug, PartialEq, CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
    }
}

/// The App that the field steps called by hand build from `text`.
fn by_hand(text: &str) -> Result<App, String> {
    Ok(App::builder()
        .build_config(text)?
        .build_database()
        .build_cache()
        .finalize_build())
}

// Property: for each branch, the composite returns what that branch's chain returns when its
//   steps are called by hand.
// Relies on: each step's insertion (field_step.rs); the fields' order does not change the record.
// Reaches: both values of `database_first` take their own chain; "" fails in the shared first
//   step.
#[test]
fn each_branch_returns_what_its_chain_returns() {
    for database_first in [true, false] {
        for text in ["main", ""] {
            let composite = App::builder()
                .build_in_either_order(text, database_first)
                .map(FinalizeBuild::finalize_build);

            assert_eq!(
                composite,
                by_hand(text),
                "the branch with database_first = {database_first} for {text:?}",
            );
        }
    }
}

// Two chains of different lengths, through different intermediate outputs, meet at one output:
// three field steps, or a record step and a field step.
#[cgp_builder]
#[use_builder(BuildDefaultConfig, BuildDatabase, BuildCache => Built)]
#[use_builder(BuildStorage, BuildCache => Built)]
pub fn build_default_or_named(self, name: Option<&str>) -> Built {
    match name {
        None => self.build_default_config().build_database().build_cache(),
        Some(name) => self.build_storage(name).build_cache(),
    }
}

// The same chains under `#[finalize]`, whose last output stays hidden.
#[cgp_builder]
#[finalize]
#[use_builder(BuildDefaultConfig, BuildDatabase, BuildCache)]
#[use_builder(BuildStorage, BuildCache)]
pub fn finish_default_or_named(self, name: Option<&str>) -> App {
    match name {
        None => self.build_default_config().build_database().build_cache(),
        Some(name) => self.build_storage(name).build_cache(),
    }
}

/// The App that `name` builds through either chain, or the default chain without a name.
fn expected_app(name: &str) -> App {
    App {
        config: Config {
            name: name.to_owned(),
        },
        database: Database {
            url: format!("db://{name}"),
        },
        cache: Cache {
            name: format!("cache-{name}"),
        },
    }
}

// Property: chains of different lengths and intermediate outputs that build the same fields end
//   at one output, and each returns what its steps called by hand return.
// Relies on: the record step's insertion of both fields (record_step.rs).
// Reaches: `None` takes the three field steps, and `Some` the record step.
#[test]
fn chains_of_different_lengths_meet_at_the_last_output() {
    assert_eq!(
        App::builder().build_default_or_named(None).finalize_build(),
        expected_app("default"),
    );
    assert_eq!(
        App::builder()
            .build_default_or_named(Some("named"))
            .finalize_build(),
        expected_app("named"),
    );
}

// The same chains under `#[finalize]` in an async composite whose steps are plain and sync.
#[cgp_builder]
#[finalize]
#[async_trait]
#[use_builder(BuildDefaultConfig, BuildDatabase, BuildCache)]
#[use_builder(BuildStorage, BuildCache)]
pub async fn finish_default_or_named_async(self, name: Option<&str>) -> App {
    match name {
        None => self.build_default_config().build_database().build_cache(),
        Some(name) => self.build_storage(name).build_cache(),
    }
}

// Property: a finalizing composite over chains of different lengths returns the finished App of
//   the chain its body takes, from a sync body in a closure and from an async body in a block.
// Relies on: chains_of_different_lengths_meet_at_the_last_output for each chain's output.
// Reaches: the async composite has a plain success type, so it runs the `async move` block and
//   calls `finalize_build` on the value, without mapping a `Result`.
#[test]
fn finalizing_composites_over_chains_of_different_lengths() {
    for name in [None, Some("named")] {
        let expected = expected_app(name.unwrap_or("default"));

        assert_eq!(
            App::builder().finish_default_or_named(name),
            expected,
            "sync, {name:?}"
        );
        assert_eq!(
            futures::executor::block_on(App::builder().finish_default_or_named_async(name)),
            expected,
            "async, {name:?}",
        );
    }
}

#[cgp_fn]
#[builder(database => build_replica)]
pub fn connect_replica(&self, #[implicit] config: &Config) -> Database {
    Database {
        url: format!("replica://{}", config.name),
    }
}

// Shows: two chains that start with the same unnamed step, `BuildConfig`, share its output: the
//   impl's parameters are `__Chain0Step0__` and `Built`, each once, without `__Chain1Step0__`; the
//   predicate `Self: BuildConfig<Output = __Chain0Step0__>` appears once, and both
//   `__Chain0Step0__: BuildDatabase<Output = Built>` and
//   `__Chain0Step0__: BuildReplica<Output = Built>` start from it; and one
//   `HasErrorType<Error = ...>` bound per parameter.
snapshot_cgp_builder! {
    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(BuildConfig, BuildDatabase => Built)]
    #[use_builder(BuildConfig, BuildReplica => Built)]
    pub fn build_either_way(self, text: &str, primary: bool) -> Result<Built, Error> {
        let with_config = self.build_config(text)?;

        if primary {
            Ok(with_config.build_database())
        } else {
            Ok(with_config.build_replica())
        }
    }

    expand_build_either_way(output) {
        insta::assert_snapshot!(output, @"
        ///The composite builder `build_either_way`, which chains builder steps.
        pub trait BuildEitherWay: IsCompositeBuilderStep + HasErrorType {
            ///The record after the composite's steps.
            type Output;
            ///The `build_either_way` composite builder step.
            fn build_either_way(
                self,
                text: &str,
                primary: bool,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, __Chain0Step0__, Built> BuildEitherWay for __Context__
        where
            Self: HasErrorType,
            Self: BuildConfig<Output = __Chain0Step0__>,
            __Chain0Step0__: BuildDatabase<Output = Built>,
            __Chain0Step0__: BuildReplica<Output = Built>,
            __Chain0Step0__: HasErrorType<Error = <Self as HasErrorType>::Error>,
            Built: HasErrorType<Error = <Self as HasErrorType>::Error>,
        {
            ///The record after the composite's steps.
            type Output = Built;
            fn build_either_way(
                self,
                text: &str,
                primary: bool,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let with_config = self.build_config(text)?;
                if primary {
                    Ok(with_config.build_database())
                } else {
                    Ok(with_config.build_replica())
                }
            }
        }
        ");
    }
}

// Property: for each branch of a composite whose chains share an unnamed first step, the composite
//   returns what that branch's steps called by hand return.
// Relies on: each step's insertion (field_step.rs), and the merged output that
//   chain_predicates.rs checks.
// Reaches: both values of `primary` take their own chain after the shared step; "" fails in the
//   shared step.
#[test]
fn chains_that_share_an_unnamed_step_return_what_their_steps_return() {
    for primary in [true, false] {
        for text in ["main", ""] {
            let composite = App::builder()
                .build_either_way(text, primary)
                .map(|built| built.build_cache().finalize_build());

            let by_hand = App::builder().build_config(text).map(|with_config| {
                let built = if primary {
                    with_config.build_database()
                } else {
                    with_config.build_replica()
                };
                built.build_cache().finalize_build()
            });

            assert_eq!(
                composite, by_hand,
                "the branch with primary = {primary} for {text:?}",
            );
        }
    }
}
