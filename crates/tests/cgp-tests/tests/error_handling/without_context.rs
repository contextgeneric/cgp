//! `RaiseErrorWithoutContext` and `WrapErrorWithoutContext` serve a raise and a wrap made with a
//! receiver through the context's own `CanRaiseError` and `CanWrapError`, discarding the context.
//! The tests wire them by their bare keys and, inside `DefaultNamespace`, by each key's path.
//!
//! See cgp-knowledge-base/cgp/reference/providers/error_providers.md.

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::prelude::*;

use self::providers::{MarkRaised, PrefixDetail};

/// The test's own providers, kept in a module of their own. The contexts also implement their
/// provider traits, so importing those traits here would make the contexts' calls below ambiguous.
mod providers {
    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserComponent, ErrorWrapper, ErrorWrapperComponent,
    };
    use cgp::prelude::*;

    /// Raises a `u32` as `"raised {code}"`, so a test can tell the plain raiser's output.
    #[cgp_impl(new MarkRaised)]
    #[use_type(HasErrorType.{Error = String})]
    impl ErrorRaiser<u32> {
        fn raise_error(code: u32) -> Error {
            format!("raised {code}")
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
}

/// A context that wires the components with a context by their bare keys.
pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: MarkRaised,
        ErrorWrapperComponent: PrefixDetail,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}

/// A context in `DefaultNamespace` that wires every error component by its key's path. A
/// whole-path entry such as `@cgp.core.error` beside them would overlap those paths (`E0119`).
pub struct NamespacedApp;

delegate_components! {
    NamespacedApp {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
        @cgp.core.error.raiser.ErrorRaiserComponent: MarkRaised,
        @cgp.core.error.wrapper.ErrorWrapperComponent: PrefixDetail,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.wrapper.ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}

check_components! {
    App {
        ErrorRaiserWithContextComponent: u32,
        ErrorWrapperWithContextComponent: &'static str,
    }
}

check_components! {
    #[check_trait(CheckNamespacedApp)]
    NamespacedApp {
        ErrorRaiserWithContextComponent: u32,
        ErrorWrapperWithContextComponent: &'static str,
    }
}

// Property: for all contexts c wired to `RaiseErrorWithoutContext` and `WrapErrorWithoutContext`,
//   and for all sources s and details d, `c.raise_error_with_context(s) == C::raise_error(s)` and
//   `c.wrap_error_with_context(e, d) == C::wrap_error(e, d)`.
// Relies on: `MarkRaised` and `PrefixDetail`, plain on reading.
// Reaches: each call goes to a component with a context, whose only provider here is the
//   forwarding one, and each result carries the plain provider's mark, which only `raise_error` or
//   `wrap_error` adds.
fn check_forwarding<C>(context: &C)
where
    C: HasErrorType<Error = String>
        + CanRaiseError<u32>
        + CanWrapError<&'static str>
        + CanRaiseErrorWithContext<u32>
        + CanWrapErrorWithContext<&'static str>,
{
    let raised = context.raise_error_with_context(7);
    assert_eq!(
        raised,
        C::raise_error(7),
        "the raise reaches `CanRaiseError` unchanged"
    );
    assert_eq!(raised, "raised 7");

    let wrapped = context.wrap_error_with_context(raised.clone(), "loading");
    assert_eq!(
        wrapped,
        C::wrap_error(raised, "loading"),
        "the wrap reaches `CanWrapError` unchanged"
    );
    assert_eq!(wrapped, "loading: raised 7");
}

#[test]
fn providers_without_context_forward_by_bare_keys() {
    check_forwarding(&App);
}

#[test]
fn providers_without_context_forward_by_key_paths() {
    check_forwarding(&NamespacedApp);
}
