//! The `#[cgp_fn]` expansion of a `#[handle_error]` function that uses each magic method once.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md (Snapshots).

use core::num::ParseIntError;
use std::io;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

pub trait Validate: HasErrorType {
    fn validate(&self, value: u32) -> Result<(), Self::Error>;
}

fn read(path: &str) -> Result<String, io::Error> {
    std::fs::read_to_string(path)
}

// Shows: each magic method becomes its inline `match`, or for `raise_error!` its direct call, on
// the error traits with a context through `::cgp::macro_prelude`, each call passing
// `Borrow::<Self>::borrow(&self)` first and each message as a `FormattedArguments`, with `Self` as
// the context; the `where` clause
// lists `#[handle_error(...)]`'s bound first, then each body bound in the order of first use, once
// each; and the trait and the impl gain the `HasErrorType` import once.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[uses(Validate)]
    #[handle_error(io::Error)]
    pub fn load_level(&self, path: &str) -> Result<u32, Error> {
        let text = read(path).raise_error()?;
        let level = text.trim().parse::<u32>().raise_and_wrap_error::<ParseIntError>("parsing {path}")?;
        self.validate(level).wrap_error("validating {path}")?;
        if level > 3 {
            return Err(raise_error!("{path} sets level {level}"));
        }
        text.parse::<u32>().raise_error::<ParseIntError>()
    }

    expand_load_level(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `load_level` operation.
        pub trait LoadLevel: HasErrorType {
            ///The `load_level` operation.
            fn load_level(&self, path: &str) -> Result<u32, <Self as HasErrorType>::Error>;
        }
        impl<__Context__> LoadLevel for __Context__
        where
            Self: Validate,
            Self: CanRaiseErrorWithContext<io::Error> + CanRaiseErrorWithContext<ParseIntError>
                + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>
                + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
            Self: HasErrorType,
        {
            fn load_level(&self, path: &str) -> Result<u32, <Self as HasErrorType>::Error> {
                let text = match read(path) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <Self as CanRaiseErrorWithContext<
                                _,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<Self>::borrow(&self),
                                __error__,
                            ),
                        )
                    }
                }?;
                let level = match text.trim().parse::<u32>() {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <Self as CanWrapErrorWithContext<
                                _,
                            >>::wrap_error_with_context(
                                ::core::borrow::Borrow::<Self>::borrow(&self),
                                <Self as CanRaiseErrorWithContext<
                                    ParseIntError,
                                >>::raise_error_with_context(
                                    ::core::borrow::Borrow::<Self>::borrow(&self),
                                    __error__,
                                ),
                                FormattedArguments::new(::core::format_args!("parsing {path}")),
                            ),
                        )
                    }
                }?;
                match self.validate(level) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <Self as CanWrapErrorWithContext<
                                _,
                            >>::wrap_error_with_context(
                                ::core::borrow::Borrow::<Self>::borrow(&self),
                                __error__,
                                FormattedArguments::new(
                                    ::core::format_args!("validating {path}"),
                                ),
                            ),
                        )
                    }
                }?;
                if level > 3 {
                    return Err(
                        <Self as CanRaiseErrorWithContext<
                            _,
                        >>::raise_error_with_context(
                            ::core::borrow::Borrow::<Self>::borrow(&self),
                            FormattedArguments::new(
                                ::core::format_args!("{path} sets level {level}"),
                            ),
                        ),
                    );
                }
                match text.parse::<u32>() {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <Self as CanRaiseErrorWithContext<
                                ParseIntError,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<Self>::borrow(&self),
                                __error__,
                            ),
                        )
                    }
                }
            }
        }
        "#)
    }
}
