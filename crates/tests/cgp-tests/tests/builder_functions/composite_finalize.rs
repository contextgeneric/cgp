//! A finalizing composite: `#[finalize]` bounds the last step's output by `FinalizeBuild`, runs the
//! body in a `move` closure or an `async move` block, and finishes the build. An initializer
//! composite then builds the context in one call. A composite that returns `Self::Target` finishes
//! any context whose steps it chains.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/finalize.md.

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::core::field::traits::{BuildField, FinalizeBuild};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_builder;
use futures::executor::block_on;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub size: u32,
}

#[derive(Debug, PartialEq)]
pub struct Cache {
    pub capacity: u32,
}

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

#[cgp_fn]
#[use_type(HasErrorType.Error)]
#[uses(CanRaiseError<String>)]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Result<Cache, Error> {
    if config.size == 0 {
        return Err(Self::raise_error("an empty cache".to_owned()));
    }

    Ok(Cache {
        capacity: config.size * 2,
    })
}

#[cgp_fn]
#[async_trait]
#[use_type(HasErrorType.Error)]
#[builder(cache => fetch_cache)]
pub async fn load_cache(&self, #[implicit] config: &Config) -> Result<Cache, Error> {
    Ok(Cache {
        capacity: config.size * 3,
    })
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

// Shows: a trait `LoadApp: IsCompositeBuilderStep + HasErrorType` with `type Output` and
//   `fn load_app(text: &str) -> Result<Self::Output, ...::Error>`; an impl over `__Context__` and
//   `__Last__` with `Self: InitConfig<Output = __Chain0Step0__>`,
//   `__Chain0Step0__: BuildCache<Output = __Last__>`, the `HasErrorType` bound on both outputs, and
//   `__Last__: FinalizeBuild<Target = Self>`; `type Output = Self`; and a body that runs the user's
//   body in `(move || -> Result<__Last__, ...> { ... })()` and maps its result through
//   `<__Last__ as FinalizeBuild>::finalize_build`.
snapshot_cgp_builder! {
    #[cgp_builder]
    #[finalize]
    #[use_type(HasErrorType.Error)]
    #[use_builder(InitConfig, BuildCache)]
    pub fn load_app(text: &str) -> Result<Self, Error> {
        Self::init_config(text)?.build_cache()
    }

    expand_load_app(output) {
        insta::assert_snapshot!(output, @"
        ///The composite builder `load_app`, which chains builder steps.
        pub trait LoadApp: IsCompositeBuilderStep + HasErrorType {
            ///The record after the composite's steps.
            type Output;
            ///The `load_app` composite builder step.
            fn load_app(text: &str) -> Result<Self::Output, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, __Chain0Step0__, __Last__> LoadApp for __Context__
        where
            Self: HasErrorType,
            Self: InitConfig<Output = __Chain0Step0__>,
            __Chain0Step0__: BuildCache<Output = __Last__>,
            __Chain0Step0__: HasErrorType<Error = <Self as HasErrorType>::Error>,
            __Last__: HasErrorType<Error = <Self as HasErrorType>::Error>,
            __Last__: FinalizeBuild<Target = Self>,
        {
            ///The record after the composite's steps.
            type Output = Self;
            fn load_app(text: &str) -> Result<Self::Output, <Self as HasErrorType>::Error> {
                let __built__: Result<__Last__, <Self as HasErrorType>::Error> = (move || -> Result<
                    __Last__,
                    <Self as HasErrorType>::Error,
                > { Self::init_config(text)?.build_cache() })();
                __built__.map(<__Last__ as FinalizeBuild>::finalize_build)
            }
        }
        ");
    }
}

/// The App that the steps called by hand build from `text`.
fn by_hand(text: &str) -> Result<App, String> {
    Ok(App::init_config(text)?.build_cache()?.finalize_build())
}

// Property: for all text, an initializer composite under `#[finalize]` returns what its steps
//   called by hand and `finalize_build` return.
// Relies on: G2 for each step, and G5 for the initializer (initializer_step.rs).
// Reaches: " 4" passes every step; "x" fails in init_config; "0" fails in build_cache.
#[test]
fn finalizing_composite_returns_the_hand_built_app() {
    for text in [" 4", "x", "0"] {
        assert_eq!(App::load_app(text), by_hand(text), "load_app for {text:?}");
    }
}

// Concern: a `return` or `?` in a finalizing body could leave the function with the last step's
//   output rather than the finished context.
// Handled: the body runs in a `move` closure, whose `return` and `?` leave the closure with the
//   last step's output, which the macro then finishes.
// Property: each of the body's exits returns the finished App or the step's error.
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildCache)]
pub fn load_app_early(text: &str) -> Result<Self, Error> {
    let with_config = Self::init_config(text)?;

    if text.starts_with(' ') {
        return with_config.build_cache();
    }

    with_config.build_cache()
}

#[test]
fn return_and_question_mark_leave_the_closure() {
    for text in [" 4", "4", "x"] {
        assert_eq!(
            App::load_app_early(text),
            by_hand(text),
            "load_app_early for {text:?}"
        );
    }
}

// The same exits in an async initializer composite.
#[cgp_builder]
#[finalize]
#[async_trait]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, FetchCache)]
pub async fn fetch_app(text: &str) -> Result<Self, Error> {
    let with_config = Self::init_config(text)?;

    if text.starts_with(' ') {
        return with_config.fetch_cache().await;
    }

    with_config.fetch_cache().await
}

// Property: an async finalizing composite returns what its steps called by hand and
//   `finalize_build` return, through either exit of its body.
// Reaches: " 4" takes the `return`, "4" the last expression, and "x" fails in init_config.
#[test]
fn async_finalizer_with_return_and_question_mark() {
    for text in [" 4", "4", "x"] {
        let by_hand = App::init_config(text)
            .map(|with_config| block_on(with_config.fetch_cache()))
            .and_then(|built| built.map(FinalizeBuild::finalize_build));

        assert_eq!(
            block_on(App::fetch_app(text)),
            by_hand,
            "fetch_app for {text:?}"
        );
    }
}

// A finalizing composite that takes `self` and returns `Self::Target` finishes any context.
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(BuildCache)]
pub fn finish_with_cache(self) -> Result<Self::Target, Error> {
    self.build_cache()
}

#[derive(Debug, PartialEq, CgpData)]
pub struct OtherApp {
    pub config: Config,
    pub cache: Cache,
    pub label: String,
}

delegate_components! {
    OtherApp {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
    }
}

// Property: a finalizing composite that returns `Self::Target` finishes the target of the
//   partial record it takes, for each context whose steps it chains.
// Reaches: both partial records hold every field but `cache`, which build_cache inserts.
#[test]
fn generic_finalizer_serves_two_contexts() {
    let app = App::init_config("2").unwrap().finish_with_cache();
    assert_eq!(app, by_hand("2"));

    let other = OtherApp::init_config("2")
        .unwrap()
        .build_field(
            core::marker::PhantomData::<Symbol!("label")>,
            "other".to_owned(),
        )
        .finish_with_cache();
    assert_eq!(
        other,
        Ok(OtherApp {
            config: Config { size: 2 },
            cache: Cache { capacity: 4 },
            label: "other".to_owned(),
        }),
    );
}

// An async finalizing composite that takes `self` and returns `Self::Target`.
#[cgp_builder]
#[finalize]
#[async_trait]
#[use_type(HasErrorType.Error)]
#[use_builder(FetchCache)]
pub async fn finish_fetched(self) -> Result<Self::Target, Error> {
    self.fetch_cache().await
}

// Property: an async finalizing composite that takes `self` returns what its step called by hand
//   and `finalize_build` return.
// Reaches: the partial record holds `config`, which fetch_cache reads.
#[test]
fn async_finalizer_takes_self() {
    let by_hand =
        block_on(App::init_config("2").unwrap().fetch_cache()).map(FinalizeBuild::finalize_build);

    assert_eq!(
        block_on(App::init_config("2").unwrap().finish_fetched()),
        by_hand,
    );
}
