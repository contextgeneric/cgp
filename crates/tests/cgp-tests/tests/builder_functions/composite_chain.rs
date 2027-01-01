//! A composite builder: `#[cgp_builder]` turns a function that calls builder steps into a builder
//! step of its own. Its impl chains the steps that its `#[use_builder]` attribute declares, and
//! binds each `=> Name` to a type parameter. It also bounds every step output to share the
//! context's `Error`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_builder.md.

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_builder;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub name: String,
    pub size: u32,
}

#[derive(Debug, PartialEq)]
pub struct Database {
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub struct Cache {
    pub capacity: u32,
}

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

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<String>)]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Result<Database, Error> {
    if config.name.is_empty() {
        return Err(Self::raise_error("an empty database name".to_owned()));
    }

    Ok(Database {
        url: format!("db://{}", config.name),
    })
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache {
        capacity: config.size * 2,
    }
}

#[cgp_fn]
#[builder(config => build_config_concrete)]
pub fn parse_config(&self, text: &str) -> Result<Config, ParseIntError> {
    Ok(Config {
        name: "concrete".to_owned(),
        size: text.trim().parse()?,
    })
}

// Shows: a trait `BuildConfigAndDatabase: IsCompositeBuilderStep + HasErrorType` with
//   `type Output` and
//   `fn build_config_and_database(self, text: &str) -> Result<Self::Output, ...::Error>`; an
//   impl over `__Context__`, `WithConfig`, and `WithDatabase`, whose predicates are
//   `Self: BuildConfig<Output = WithConfig>`, `WithConfig: BuildDatabase<Output = WithDatabase>`,
//   and for each of `WithConfig` and `WithDatabase`
//   `HasErrorType<Error = <Self as HasErrorType>::Error>`; `type Output = WithDatabase`; and the
//   body as written.
snapshot_cgp_builder! {
    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(BuildConfig => WithConfig, BuildDatabase => WithDatabase)]
    pub fn build_config_and_database(self, text: &str) -> Result<WithDatabase, Error> {
        let with_config: WithConfig = self.build_config(text)?;

        with_config.build_database()
    }

    expand_build_config_and_database(output) {
        insta::assert_snapshot!(output, @"
        ///The composite builder `build_config_and_database`, which chains builder steps.
        pub trait BuildConfigAndDatabase: IsCompositeBuilderStep + HasErrorType {
            ///The record after the composite's steps.
            type Output;
            ///The `build_config_and_database` composite builder step.
            fn build_config_and_database(
                self,
                text: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, WithConfig, WithDatabase> BuildConfigAndDatabase for __Context__
        where
            Self: HasErrorType,
            Self: BuildConfig<Output = WithConfig>,
            WithConfig: BuildDatabase<Output = WithDatabase>,
            WithConfig: HasErrorType<Error = <Self as HasErrorType>::Error>,
            WithDatabase: HasErrorType<Error = <Self as HasErrorType>::Error>,
        {
            ///The record after the composite's steps.
            type Output = WithDatabase;
            fn build_config_and_database(
                self,
                text: &str,
            ) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let with_config: WithConfig = self.build_config(text)?;
                with_config.build_database()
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

/// The App that the steps called by hand build from `text`.
fn by_hand(text: &str) -> Result<App, String> {
    Ok(App::builder()
        .build_config(text)?
        .build_database()?
        .build_cache()
        .finalize_build())
}

// Property: for all text, a composite returns what its chain's steps called one by one return,
//   for the text that every step accepts and for the error of the step that rejects it.
// Relies on: each step's insertion and error (field_step.rs).
// Reaches: "main, 4" passes both steps; "main, x" fails in build_config; " , 4" passes
//   build_config with an empty name, which build_database rejects.
#[test]
fn composite_returns_what_its_steps_return() {
    for text in ["main, 4", "main, x", " , 4"] {
        let composite = App::builder()
            .build_config_and_database(text)
            .map(|built| built.build_cache().finalize_build());

        assert_eq!(composite, by_hand(text), "the composite for {text:?}");
    }
}

// Concern: a plain step between fallible ones has a builder trait without `HasErrorType`, so the
//   `?` after the next step could fail to convert its error.
// Handled: `#[use_type(HasErrorType.Error)]` bounds every step output to share the context's
//   `Error`, the plain step's output included.
// Property: the composite returns what its steps called one by one return.
#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(BuildConfig => WithConfig, BuildCache => WithCache, BuildDatabase => Built)]
pub fn build_around_a_plain_step(self, text: &str) -> Result<Built, Error> {
    let with_cache: WithCache = self.build_config(text)?.build_cache();

    with_cache.build_database()
}

#[test]
fn plain_step_between_fallible_steps() {
    for text in ["main, 4", " , 4"] {
        let composite = App::builder()
            .build_around_a_plain_step(text)
            .map(FinalizeBuild::finalize_build);

        assert_eq!(composite, by_hand(text), "the composite for {text:?}");
    }
}

// A composite of composites, with `mut self`, a custom trait name, and a final output that the
// body raises an error through, under a `where` bound on its name.
#[cgp_builder(BuildEverything)]
#[use_type(HasErrorType.Error)]
#[use_builder(BuildConfigAndDatabase => WithDatabase, BuildCache => Built)]
pub fn build_everything(mut self, text: &str) -> Result<Built, Error>
where
    Built: CanRaiseError<String>,
{
    // The `mut` binding lets the body borrow the partial record mutably before the first step.
    let _: &mut Self = &mut self;
    let built = self.build_config_and_database(text)?.build_cache();

    if text.ends_with('!') {
        return Err(Built::raise_error(format!("a shouted text {text:?}")));
    }

    Ok(built)
}

// Property: a composite that names another composite in `#[use_builder]` returns what the inner
//   composite and the remaining step return, and its `where` clause bounds a named output.
// Relies on: composite_returns_what_its_steps_return for the inner composite.
// Reaches: `mut self` compiles in the impl, while the trait's declaration drops the `mut`;
//   "main, 4!" passes every step and then raises through the final output.
#[test]
fn composite_of_composites_with_mut_self() {
    for text in ["main, 4", "main, x"] {
        let composite = App::builder()
            .build_everything(text)
            .map(FinalizeBuild::finalize_build);

        assert_eq!(composite, by_hand(text), "the composite for {text:?}");
    }

    assert_eq!(
        App::builder().build_everything("main, 4!").err(),
        Some("bad size in \"main, 4!\"".to_owned()),
        "the size check fails before the shout check",
    );
}

// A composite without `#[use_type]`, over steps with a concrete error, gets no shared-type bounds.
#[cgp_builder]
#[use_builder(BuildConfigConcrete => WithConfig, BuildCache => Built)]
pub fn build_concrete(self, text: &str) -> Result<Built, ParseIntError> {
    Ok(self.build_config_concrete(text)?.build_cache())
}

// Property: a composite without imports chains steps whose error is concrete, and returns the
//   step's error unchanged.
// Reaches: "3" parses; "x" fails in parse_config's `parse`.
#[test]
fn concrete_error_composite_needs_no_bound() {
    let built = App::builder().build_concrete("3").unwrap();
    assert_eq!(
        built.build_database().unwrap().finalize_build().cache,
        Cache { capacity: 6 },
    );

    assert!(
        App::builder().build_concrete("x").is_err(),
        "x fails to parse"
    );
}

// A generic step and a generic composite: the composite's parameter reaches the step's trait in
// `#[use_builder]`, and the step's own arguments take the `Output` binding.
#[cgp_fn]
#[builder(label => build_label)]
pub fn make_label<T: Default + ToString>(&self) -> String {
    T::default().to_string()
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Labelled {
    pub label: String,
}

#[cgp_builder]
#[use_builder(BuildLabel<T> => Built)]
pub fn build_label_from<T: Default + ToString>(self) -> Built {
    BuildLabel::<T>::build_label(self)
}

// Property: a generic composite passes its parameter to a generic step, and returns what the
//   step called by hand returns. The function's parameter becomes the trait's, as `#[cgp_fn]`
//   gives it, so the calls name it through the trait.
// Reaches: `u32` and `bool` give the step two different default values.
#[test]
fn generic_composite_passes_its_parameter_to_the_step() {
    assert_eq!(
        BuildLabelFrom::<u32>::build_label_from(Labelled::builder()).finalize_build(),
        BuildLabel::<u32>::build_label(Labelled::builder()).finalize_build(),
    );
    assert_eq!(
        BuildLabelFrom::<bool>::build_label_from(Labelled::builder())
            .finalize_build()
            .label,
        "false",
    );
}

// A composite whose success type is concrete: the body finishes the last named output under its
// own `where` bound, and `Output` is the success type.
#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(BuildConfigAndDatabase => WithDatabase, BuildCache => WithCache)]
pub fn build_whole_app(self, text: &str) -> Result<App, Error>
where
    WithCache: FinalizeBuild<Target = App>,
{
    Ok(self
        .build_config_and_database(text)?
        .build_cache()
        .finalize_build())
}

// Property: a composite with a concrete success type returns what its steps called by hand and
//   `finalize_build` return.
// Reaches: "main, 4" passes every step, and "main, x" fails in build_config.
#[test]
fn concrete_success_type_finishes_under_a_where_bound() {
    for text in ["main, 4", "main, x"] {
        assert_eq!(
            App::builder().build_whole_app(text),
            by_hand(text),
            "for {text:?}"
        );
    }
}

// A step with a concrete error inside an abstract composite: `?` converts its error through
// `From`, which the composite bounds in its `where` clause on the imported `Error`.
pub mod mixed_errors {
    use super::*;

    #[derive(Debug, PartialEq)]
    pub enum AppError {
        Parse(ParseIntError),
        Message(String),
    }

    impl From<ParseIntError> for AppError {
        fn from(error: ParseIntError) -> Self {
            Self::Parse(error)
        }
    }

    impl From<String> for AppError {
        fn from(message: String) -> Self {
            Self::Message(message)
        }
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub struct Mixed {
        pub config: Config,
        pub database: Database,
    }

    delegate_components! {
        Mixed {
            ErrorTypeProviderComponent: UseType<AppError>,
            ErrorRaiserComponent: RaiseFrom,
        }
    }

    #[cgp_builder]
    #[use_type(HasErrorType.Error)]
    #[use_builder(BuildConfigConcrete => WithConfig, BuildDatabase => Built)]
    pub fn build_mixed(self, text: &str) -> Result<Built, Error>
    where
        Error: From<ParseIntError>,
    {
        self.build_config_concrete(text)?.build_database()
    }

    // Property: a composite under `#[use_type]` chains a step with a concrete error, whose error
    //   `?` converts through the `From` bound in the composite's `where` clause into the context's
    //   error, and then a step with the context's error.
    // Relies on: `#[use_type]` rewriting `Error` in the composite's `where` clause.
    // Reaches: "4" passes both steps; "x" fails in parse_config's `parse`.
    #[test]
    fn concrete_step_error_converts_through_a_where_bound() {
        let built = Mixed::builder()
            .build_mixed("4")
            .map(FinalizeBuild::finalize_build);
        assert_eq!(
            built.map(|mixed| mixed.database),
            Ok(Database {
                url: "db://concrete".to_owned(),
            }),
        );

        let error = Mixed::builder().build_mixed("x").err();
        assert!(
            matches!(error, Some(AppError::Parse(_))),
            "the parse error converts into AppError::Parse, got {error:?}",
        );
    }
}
