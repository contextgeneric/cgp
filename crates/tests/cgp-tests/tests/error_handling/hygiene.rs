//! The expansion names every CGP item through `::cgp`, so a `#[handle_error]` function or provider
//! compiles in a module that does not import the prelude.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent,
};
use cgp::prelude::*;

#[cgp_component(ScoreChecker)]
#[use_type(HasErrorType.Error)]
pub trait CanCheckScore {
    fn check_score(&self, score: u32) -> Result<u32, Error>;
}

pub struct App;

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

#[cgp_impl(FormatMessage)]
impl<'a> ErrorRaiserWithContext<FormattedArguments<'a>> for App {
    fn raise_error_with_context(&self, message: FormattedArguments<'a>) -> String {
        format!("app: {}", message.arguments)
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        [ErrorRaiserComponent, ErrorRaiserWithContextComponent]: FormatMessage,
        ScoreCheckerComponent: without_prelude::CheckScoreBelowTen,
    }
}

/// Imports nothing from `cgp`, and names the macro by its path.
pub mod without_prelude {
    #[cgp::prelude::cgp_fn]
    #[handle_error]
    pub fn check_level(level: u32) -> Result<u32, Error> {
        if level <= 3 {
            Ok(level)
        } else {
            Err(raise_error!("level {level} is above 3"))
        }
    }

    #[cgp::prelude::cgp_fn]
    #[handle_error]
    pub fn check_name(&self, name: &str) -> Result<(), Error> {
        Err(raise_error!("bad name {name}"))
    }

    #[cgp::prelude::cgp_impl(new CheckScoreBelowTen)]
    #[handle_error]
    impl super::ScoreChecker {
        fn check_score(&self, score: u32) -> Result<u32, Error> {
            if score < 10 {
                Ok(score)
            } else {
                Err(raise_error!("score {score} is not below 10"))
            }
        }
    }
}

use without_prelude::{CheckLevel, CheckName};

// Property: the expansion does not depend on the caller's imports.
// Concern: an earlier draft of the visitor named the bounds of a function without a receiver as a
// bare `CanRaiseError`, which failed with `E0405` in a module without the prelude; a receiver adds
// the paths of `CanRaiseErrorWithContext` and `Borrow`, and a provider adds its context type in
// place of `Self`.
// Handled: the expansion names every CGP item through `::cgp::macro_prelude` and every standard one
// through `::core`.
// Relies on: the desugaring's unit tests in `cgp-macro-tests`' `error_handling_desugar` target.
#[test]
fn compiles_without_the_prelude() {
    assert_eq!(App::check_level(2), Ok(2));
    assert_eq!(App::check_level(5), Err("level 5 is above 3".to_owned()));
    assert_eq!(App.check_name("x"), Err("app: bad name x".to_owned()));
    assert_eq!(App.check_score(4), Ok(4));
    assert_eq!(
        App.check_score(12),
        Err("app: score 12 is not below 10".to_owned())
    );
}
