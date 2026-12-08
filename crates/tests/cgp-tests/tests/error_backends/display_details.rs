//! Each backend's standard-error provider, `RaiseAnyhowError`, `RaiseEyreError`, and
//! `RaiseBoxedStdError`, wraps any `Display` detail, not only a string: a number and a type of the
//! test's own become the outermost message, above the raised error.
//!
//! See cgp-knowledge-base/projects/error/cgp-error-anyhow/testing.md.

use core::fmt::{self, Display};
use std::io;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::prelude::*;

/// A detail that implements `Display` and nothing else a string would.
pub struct Step(pub u32);

impl Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at step {}", self.0)
    }
}

macro_rules! backend_app {
    ($app:ident, $use:ty, $raise:ty) => {
        pub struct $app;

        delegate_components! {
            $app {
                ErrorTypeProviderComponent: $use,
                [ErrorRaiserComponent, ErrorWrapperComponent]: $raise,
            }
        }

        check_components! {
            $app {
                ErrorRaiserComponent: io::Error,
                ErrorWrapperComponent: [u32, Step],
            }
        }
    };
}

backend_app!(
    AnyhowApp,
    cgp_error_anyhow::UseAnyhowError,
    cgp_error_anyhow::RaiseAnyhowError
);
backend_app!(
    EyreApp,
    cgp_error_eyre::UseEyreError,
    cgp_error_eyre::RaiseEyreError
);
backend_app!(
    StdApp,
    cgp_error_std::UseBoxedStdError,
    cgp_error_std::RaiseBoxedStdError
);

// Property: for every backend B in {anyhow, eyre, std} and every detail d: Display + Send + Sync +
//   'static, wrapping an error with d through B's standard-error provider makes d's `Display` text
//   the error's outermost message, with the wrapped error's messages after it in `{:#}`.
// Concern: a wrapper that served only string-like details, as one bounded on `AsRef<str>` or keyed
//   on the detail's kind would if it routed non-string types elsewhere, still passes the tests that
//   wrap `&'static str` and `String`; a number and a type of the test's own catch it.
// Handled: each wrapper passes the detail to its library (`context`, `wrap_err`, or `WrapError`
//   through `to_string`), which prints it with `Display`.
#[test]
fn test_backends_wrap_display_details() {
    let anyhow = AnyhowApp::raise_error(io::Error::other("disk full"));
    let anyhow = AnyhowApp::wrap_error(anyhow, 42u32);
    let anyhow = AnyhowApp::wrap_error(anyhow, Step(3));
    assert_eq!(format!("{anyhow}"), "at step 3");
    assert_eq!(format!("{anyhow:#}"), "at step 3: 42: disk full");

    let eyre = EyreApp::raise_error(io::Error::other("disk full"));
    let eyre = EyreApp::wrap_error(eyre, 42u32);
    let eyre = EyreApp::wrap_error(eyre, Step(3));
    assert_eq!(format!("{eyre}"), "at step 3");
    assert_eq!(format!("{eyre:#}"), "at step 3: 42: disk full");

    let std = StdApp::raise_error(io::Error::other("disk full"));
    let std = StdApp::wrap_error(std, 42u32);
    let std = StdApp::wrap_error(std, Step(3));
    assert_eq!(format!("{std}"), "at step 3");
    assert_eq!(format!("{std:#}"), "at step 3: 42: disk full");
}
