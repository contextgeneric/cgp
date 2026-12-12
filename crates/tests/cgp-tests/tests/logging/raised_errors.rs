//! A higher-order raiser logs each error after its inner raiser raises it: one without a context,
//! an `ErrorRaiser` that logs through `CanLog` since `raise_error` has no receiver, and one with a
//! context, an `ErrorRaiserWithContext` that logs through `CanLogWithContext` into the calling
//! context.
//!
//! See cgp-knowledge-base/cgp/reference/components/can_raise_error.md and
//! cgp-knowledge-base/cgp/reference/attributes/handle_log.md.

use std::sync::Mutex;

use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::core::log::{LoggerComponent, LoggerWithContextComponent};
use cgp::core::log_extra::{
    CommonLogFieldsGetterComponent, EnableLog, LogFilterComponent, NoCommonLogFields,
};
use cgp::extra::error::{DisplayError, ReturnError};
use cgp::prelude::*;

use self::providers::{LogRaisedError, LogRaisedErrorWithContext};
use super::recording::{Record, Recorded, take_recorded, take_recorded_without_context};

/// The test's own providers, kept in a module of their own. The contexts also implement their
/// provider traits, so importing those traits here would make the contexts' calls ambiguous.
mod providers {
    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    };
    use cgp::prelude::*;

    /// Raises through `Inner`, then logs the raised error at ERROR, through `CanLog`.
    #[cgp_impl(new LogRaisedError<Inner>)]
    #[use_provider(Inner: ErrorRaiser<SourceError>)]
    #[use_type(HasErrorType.Error)]
    #[handle_log]
    impl<SourceError, Inner> ErrorRaiser<SourceError> {
        fn raise_error(error: SourceError) -> Error {
            let error = Inner::raise_error(error);
            log_error!(?error; "raised an error");
            error
        }
    }

    /// Raises through `Inner` with the context, then logs the raised error at ERROR, through
    /// `CanLogWithContext`.
    #[cgp_impl(new LogRaisedErrorWithContext<Inner>)]
    #[use_provider(Inner: ErrorRaiserWithContext<SourceError>)]
    #[use_type(HasErrorType.Error)]
    #[handle_log]
    impl<SourceError, Inner> ErrorRaiserWithContext<SourceError> {
        fn raise_error_with_context(&self, error: SourceError) -> Error {
            let error = Inner::raise_error_with_context(self, error);
            log_error!(?error; "raised an error");
            error
        }
    }
}

/// Raises a message from a function with a receiver.
#[cgp_fn]
#[handle_error]
pub fn fail_with_code(&self, code: u32) -> Error {
    raise_error!("code {code}")
}

/// Logs the messages it raises through `LogRaisedError`, which logs without a context.
pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: LogRaisedError<DisplayError>,
        @ErrorRaiserComponent.String: ReturnError,
        LoggerComponent: Record,
        LogFilterComponent: EnableLog,
    }
}

/// Logs the messages it raises through `LogRaisedErrorWithContext`, into its own records.
#[derive(HasField)]
pub struct ContextApp {
    pub recorded_calls: Mutex<Vec<Recorded>>,
}

delegate_components! {
    ContextApp {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: LogRaisedErrorWithContext<RaiseErrorWithoutContext>,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
        @ErrorRaiserComponent.String: ReturnError,
        LoggerWithContextComponent: Record,
        LogFilterComponent: EnableLog,
        CommonLogFieldsGetterComponent: NoCommonLogFields,
    }
}

/// The error `DisplayError`, the inner raiser of both contexts, gives alone for "code 7".
fn inner_error<Context>() -> String
where
    Context: HasErrorType<Error = String> + CanRaiseError<String>,
    DisplayError: for<'a> ErrorRaiser<Context, FormattedArguments<'a>>,
{
    <DisplayError as ErrorRaiser<Context, FormattedArguments<'_>>>::raise_error(
        FormattedArguments::new(format_args!("code {}", 7)),
    )
}

/// Checks that `recorded` holds exactly one ERROR call logging `error`.
fn check_one_error_record(recorded: &[Recorded], error: &str) {
    assert_eq!(recorded.len(), 1, "exactly one call per raise");
    let call = &recorded[0];
    assert_eq!(call.level, "LevelError");
    assert_eq!(call.message, "raised an error");
    assert_eq!(call.fields, [format!("error=debug:{error:?}")]);
}

// Property: for all source errors s raised through `LogRaisedError<Inner>`, the error is
//   `Inner::raise_error(s)`, and exactly one ERROR call logs that error, through `CanLog`.
// Relies on: `RaiseErrorWithoutContext` forwarding a raise with a receiver to `CanRaiseError`
//   (`error_handling`'s `without_context.rs`), and `Record`'s `log` recording each call into the
//   thread-local.
// Reaches: `fail_with_code` has a receiver, so its message goes through `RaiseErrorWithoutContext`
//   to `CanRaiseError<FormattedArguments>`, whose only provider is `LogRaisedError<DisplayError>`;
//   the filter admits every call, and only `log` writes the thread-local.
#[test]
fn raiser_without_context_logs_the_error_its_inner_raiser_raises() {
    take_recorded_without_context();

    let error = App.fail_with_code(7);

    assert_eq!(
        error,
        inner_error::<App>(),
        "the inner raiser's error, unchanged"
    );
    assert_eq!(error, "code 7");
    check_one_error_record(&take_recorded_without_context(), &error);
}

// Property: for all source errors s raised with a context c through
//   `LogRaisedErrorWithContext<Inner>`, the error is `Inner::raise_error_with_context(c, s)`, and
//   exactly one ERROR call logs that error, through `CanLogWithContext` into c.
// Relies on: `RaiseErrorWithoutContext` forwarding to `CanRaiseError`, and `Record`'s
//   `log_with_context` recording each call into the context's `recorded_calls`.
// Reaches: `fail_with_code` has a receiver, so its message goes to `CanRaiseErrorWithContext`, whose
//   only provider is `LogRaisedErrorWithContext`; the logger without a context is not wired, so a
//   record can come only through `log_with_context`.
#[test]
fn raiser_with_context_logs_the_error_into_its_context() {
    take_recorded_without_context();
    let app = ContextApp {
        recorded_calls: Mutex::new(Vec::new()),
    };

    let error = app.fail_with_code(7);

    assert_eq!(
        error,
        inner_error::<ContextApp>(),
        "the inner raiser's error, unchanged"
    );
    check_one_error_record(&take_recorded(&app.recorded_calls), &error);
    assert!(
        take_recorded_without_context().is_empty(),
        "the call with a context does not reach `CanLog`"
    );
}
