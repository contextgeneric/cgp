//! The expansion names every CGP item through `::cgp`, so a `#[handle_error]` function compiles in
//! a module that does not import the prelude.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/handle_error.md.

use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;

pub struct App;

#[cgp_impl(new FormatMessage)]
impl<'a> ErrorRaiser<FormattedArguments<'a>> for App {
    fn raise_error(message: FormattedArguments<'a>) -> String {
        message.arguments.to_string()
    }
}

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: FormatMessage,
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
}

use without_prelude::CheckLevel;

// Property: G7: the expansion does not depend on the caller's imports.
// Concern: the branch named the bounds of a function without a receiver as a bare `CanRaiseError`,
// which failed with `E0405` in a module without the prelude.
#[test]
fn compiles_without_the_prelude() {
    assert_eq!(App::check_level(2), Ok(2));
    assert_eq!(App::check_level(5), Err("level 5 is above 3".to_owned()));
}
