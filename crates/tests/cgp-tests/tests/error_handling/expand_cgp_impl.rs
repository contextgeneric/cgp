//! The `#[cgp_impl]` expansion of a `#[handle_error]` provider whose two methods use every magic
//! method.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_impl.md (Snapshots).

use core::fmt;
use core::num::ParseIntError;
use std::io;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_impl;

#[cgp_component(LevelLoader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoadLevel {
    fn load_level(&self, path: &str) -> Result<u32, Error>;

    fn reload_level(&self, path: &str) -> Result<u32, Error>;
}

fn read(path: &str) -> Result<String, io::Error> {
    std::fs::read_to_string(path)
}

fn write_level(text: &str) -> Result<(), fmt::Error> {
    use core::fmt::Write;
    String::new().write_str(text)
}

// Shows: each magic method becomes its inline `match`, or for `raise_error!` its direct call, on
// the error traits with a context through `::cgp::macro_prelude`, each call passing
// `Borrow::<__Context__>::borrow(&__context__)` first and each message as a `FormattedArguments`,
// with `__Context__` as the context where the `#[cgp_fn]` expansion has `Self`; the `where` clause
// lists `#[handle_error(...)]`'s bound first, then each body bound in the order of first use across
// the methods, once each, so the second method adds only `CanRaiseErrorWithContext<fmt::Error>`,
// on the provider impl and its `IsProviderFor` impl alike; and the import of `HasErrorType` appears
// once.
snapshot_cgp_impl! {
    #[cgp_impl(new LoadLevel)]
    #[handle_error(io::Error)]
    impl LevelLoader {
        fn load_level(&self, path: &str) -> Result<u32, Error> {
            let text = read(path).raise_error()?;
            let level = text.trim().parse::<u32>().raise_and_wrap_error::<ParseIntError>("parsing {path}")?;
            if level > 3 {
                return Err(raise_error!("{path} sets level {level}"));
            }
            text.parse::<u32>().raise_error::<ParseIntError>()
        }

        fn reload_level(&self, path: &str) -> Result<u32, Error> {
            let text = read(path).raise_error()?;
            write_level(&text).raise_error::<fmt::Error>()?;
            text.parse::<u32>().raise_and_wrap_error::<ParseIntError>("reloading {path}")
        }
    }

    expand_load_level(output) {
        insta::assert_snapshot!(output, @r#"
        impl<__Context__> LevelLoader<__Context__> for LoadLevel
        where
            __Context__: CanRaiseErrorWithContext<io::Error>
                + CanRaiseErrorWithContext<ParseIntError>
                + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>
                + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>
                + CanRaiseErrorWithContext<fmt::Error>,
            __Context__: HasErrorType,
        {
            fn load_level(
                __context__: &__Context__,
                path: &str,
            ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
                let text = match read(path) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <__Context__ as CanRaiseErrorWithContext<
                                _,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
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
                            <__Context__ as CanWrapErrorWithContext<
                                _,
                            >>::wrap_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                <__Context__ as CanRaiseErrorWithContext<
                                    ParseIntError,
                                >>::raise_error_with_context(
                                    ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                    __error__,
                                ),
                                FormattedArguments::new(::core::format_args!("parsing {path}")),
                            ),
                        )
                    }
                }?;
                if level > 3 {
                    return Err(
                        <__Context__ as CanRaiseErrorWithContext<
                            _,
                        >>::raise_error_with_context(
                            ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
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
                            <__Context__ as CanRaiseErrorWithContext<
                                ParseIntError,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                __error__,
                            ),
                        )
                    }
                }
            }
            fn reload_level(
                __context__: &__Context__,
                path: &str,
            ) -> Result<u32, <__Context__ as HasErrorType>::Error> {
                let text = match read(path) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <__Context__ as CanRaiseErrorWithContext<
                                _,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                __error__,
                            ),
                        )
                    }
                }?;
                match write_level(&text) {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <__Context__ as CanRaiseErrorWithContext<
                                fmt::Error,
                            >>::raise_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                __error__,
                            ),
                        )
                    }
                }?;
                match text.parse::<u32>() {
                    ::core::result::Result::Ok(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    ::core::result::Result::Err(__error__) => {
                        ::core::result::Result::Err(
                            <__Context__ as CanWrapErrorWithContext<
                                _,
                            >>::wrap_error_with_context(
                                ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                <__Context__ as CanRaiseErrorWithContext<
                                    ParseIntError,
                                >>::raise_error_with_context(
                                    ::core::borrow::Borrow::<__Context__>::borrow(&__context__),
                                    __error__,
                                ),
                                FormattedArguments::new(::core::format_args!("reloading {path}")),
                            ),
                        )
                    }
                }
            }
        }
        impl<__Context__> IsProviderFor<LevelLoaderComponent, __Context__, ()> for LoadLevel
        where
            __Context__: CanRaiseErrorWithContext<io::Error>
                + CanRaiseErrorWithContext<ParseIntError>
                + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>
                + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>
                + CanRaiseErrorWithContext<fmt::Error>,
            __Context__: HasErrorType,
        {}
        ///Provider `LoadLevel` for [`LevelLoader`].
        pub struct LoadLevel;
        "#);
    }
}
