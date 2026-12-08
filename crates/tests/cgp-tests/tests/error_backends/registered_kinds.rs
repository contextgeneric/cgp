//! A crate registers a type of its own with a backend's standard-error provider by declaring the
//! type's kinds `IsUnimplemented` and implementing the backend's per-kind traits for it: a status
//! code of the test's own raises and wraps through `RaiseAnyhowError` under the one-line wiring
//! that also serves standard errors.
//!
//! See cgp-knowledge-base/projects/error/architecture.md.

use std::io;

use cgp::core::base::traits::{DisplayImplKind, ErrorImplKind};
use cgp::core::base::types::IsUnimplemented;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::prelude::*;
use cgp_error_anyhow::{
    Error, IntoAnyhowContext, IntoAnyhowError, RaiseAnyhowError, UseAnyhowError,
};

/// A status code that implements neither `Error` nor `Display`.
pub struct Status(pub u16);

impl ErrorImplKind for Status {
    type Kind = IsUnimplemented;
}

impl DisplayImplKind for Status {
    type Kind = IsUnimplemented;
}

impl IntoAnyhowError<IsUnimplemented> for Status {
    fn into_anyhow_error(self) -> Error {
        Error::msg(format!("status {}", self.0))
    }
}

impl IntoAnyhowContext<IsUnimplemented> for Status {
    fn into_anyhow_context(self, error: Error) -> Error {
        error.context(format!("status {}", self.0))
    }
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseAnyhowError,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseAnyhowError,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: [Status, io::Error],
        ErrorWrapperComponent: [Status, &'static str],
    }
}

// Property: for a type T of another crate whose kinds are declared `IsUnimplemented` and which
//   implements the backend's per-kind traits, the one-line wiring raises T through
//   `IntoAnyhowError` and wraps with T through `IntoAnyhowContext`, beside standard errors.
// Relies on: `RaiseAnyhowError` dispatching on `ErrorImplKind` and `DisplayImplKind`, whose
//   standard paths `anyhow_raise_and_wrap.rs` pins.
// Concern: the orphan rule could reject an impl of the backend's per-kind trait for another crate's
//   type, or the declared kind could fail to select that impl.
// Handled: `Status` is this crate's own type, so the orphan rule allows both impls, and they cannot
//   overlap the `IsImplemented` blanket impls, since `Status` implements neither `Error` nor
//   `Display`.
#[test]
fn test_registered_kinds_raise_and_wrap() {
    let error = App::raise_error(Status(404));
    assert_eq!(format!("{error}"), "status 404");

    let error = App::raise_error(io::Error::other("disk full"));
    let error = App::wrap_error(error, Status(503));
    assert_eq!(format!("{error:#}"), "status 503: disk full");
    assert!(
        error.downcast_ref::<io::Error>().is_some(),
        "the standard error stays behind the registered detail"
    );
}
