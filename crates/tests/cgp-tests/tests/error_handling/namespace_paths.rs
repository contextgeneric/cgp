//! The two components that raise stand at `@cgp.core.error.raiser` in `DefaultNamespace`, the two
//! that wrap at `@cgp.core.error.wrapper`, and the error type at `@cgp.core.error`. One entry at
//! each path therefore wires both kinds of call, and a context that needs another provider for one
//! of them names the components below the path.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_raise_error.md.

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
};
use cgp::extra::error::{DebugError, RaiseFrom, ReturnError};
use cgp::prelude::*;

use self::providers::{NameContext, PrefixDetail};

/// The test's own providers, in a module of their own, since the contexts implement their provider
/// traits too and importing those traits here would make the calls below ambiguous.
mod providers {
    use cgp::core::error::{
        ErrorRaiserWithContext, ErrorRaiserWithContextComponent, ErrorWrapper,
        ErrorWrapperComponent, ErrorWrapperWithContextComponent, WrapErrorWithoutContext,
    };
    use cgp::prelude::*;

    /// Raises a `String` with the name of the context in front.
    #[cgp_impl(new NameContext)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorRaiserWithContext<String> {
        fn raise_error_with_context(&self, error: String, #[implicit] name: &str) -> Error {
            format!("[{name}] {error}")
        }
    }

    /// Wraps a `String` error with a `&'static str` detail as `"{detail}: {error}"`.
    #[cgp_impl(new PrefixDetail)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorWrapper<&'static str> {
        fn wrap_error(error: Error, detail: &'static str) -> Error {
            format!("{detail}: {error}")
        }
    }

    delegate_components! {
        PrefixDetail {
            ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        }
    }
}

/// Wires the error type, the raiser, and the wrapper with one entry each.
pub struct RoleApp;

delegate_components! {
    RoleApp {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
        @cgp.core.error.raiser: RaiseFrom,
        @cgp.core.error.wrapper: PrefixDetail,
    }
}

// Property: one entry at `@cgp.core.error.raiser` serves a raise with a receiver and without one,
//   and one at `@cgp.core.error.wrapper` serves a wrap in the same two ways.
// Relies on: `raisers_with_context.rs`, for what a provider does under the key with a context.
// Reaches: the table has no other entry for the four components, so each call resolves through the
//   entry of its path.
#[test]
fn one_entry_wires_both_ways() {
    let error = RoleApp::wrap_error(RoleApp::raise_error("bad input"), "loading");
    assert_eq!(error, "loading: bad input", "without a receiver");

    let error = RoleApp.raise_error_with_context("bad input");
    let error = RoleApp.wrap_error_with_context(error, "loading");
    assert_eq!(error, "loading: bad input", "with a receiver");
}

/// Reads the context in the raiser of calls with a receiver, and routes the others by their source.
#[derive(HasField)]
pub struct SplitApp {
    pub name: String,
}

#[derive(Debug)]
pub struct Failure;

delegate_components! {
    SplitApp {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: ReturnError,
        @cgp.core.error.raiser.ErrorRaiserComponent.Failure: DebugError,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: NameContext,
    }
}

check_components! {
    SplitApp {
        ErrorTypeProviderComponent,
        ErrorRaiserComponent: [String, Failure],
        ErrorRaiserWithContextComponent: String,
    }
}

// Property: the two components that raise take providers of their own below the path, and each of
//   them takes one for a source type.
#[test]
fn each_component_takes_its_own_provider_below_the_path() {
    let app = SplitApp {
        name: "app".to_owned(),
    };

    assert_eq!(SplitApp::raise_error("full".to_owned()), "full");
    assert_eq!(SplitApp::raise_error(Failure), "Failure");
    assert_eq!(
        app.raise_error_with_context("full".to_owned()),
        "[app] full"
    );
}
