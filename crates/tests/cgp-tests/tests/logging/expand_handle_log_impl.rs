//! The `#[cgp_impl]` expansion of a `#[handle_log]` provider with a method that has a receiver and
//! one that has none.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_impl.md (Snapshots).

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_impl;

#[cgp_component(Server)]
pub trait CanServe {
    fn serve(&self, port: u16);

    fn start();
}

// Shows: each magic macro names the provider's context, `__Context__`, as the `Self` of its filter
// and logger calls and as the context of its `LogEventWithContext`; the method without a receiver
// passes a `LogEvent`; the provider impl and its `IsProviderFor` impl carry the same filter and
// logger bounds, once per level and detail type.
snapshot_cgp_impl! {
    #[cgp_impl(new ServeAndLog)]
    #[handle_log]
    impl Server {
        fn serve(&self, port: u16) {
            log_info!(port = port; "serving");
        }

        fn start() {
            log_info!("starting");
        }
    }

    expand_serve_and_log(output) {
        insta::assert_snapshot!(output, @r#"
        impl<__Context__> Server<__Context__> for ServeAndLog
        where
            __Context__: CanFilterLog<LevelInfo>
                + for<'__log> CanLog<LevelInfo, LogEventWithContext<'__log, __Context__>>
                + for<'__log> CanLog<LevelInfo, LogEvent<'__log>>,
        {
            fn serve(__context__: &__Context__, port: u16) {
                {
                    static __CGP_LOG_SITE: LogSite = LogSite::new(
                        ::core::module_path!(),
                        ::core::module_path!(),
                        ::core::file!(),
                        ::core::line!(),
                    );
                    const __CGP_LOG_KEYS: &[&str; 1] = &["port"];
                    if <__Context__ as CanFilterLog<
                        LevelInfo,
                    >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                        let __cgp_log_value_0 = &(port);
                        <__Context__ as CanLog<
                            LevelInfo,
                            LogEventWithContext<'_, __Context__>,
                        >>::log(
                            LevelInfo,
                            LogEventWithContext {
                                context: ::core::borrow::Borrow::<
                                    __Context__,
                                >::borrow(&__context__),
                                event: LogEvent {
                                    site: &__CGP_LOG_SITE,
                                    message: ::core::format_args!("serving"),
                                    fields: LogFields::new(
                                        __CGP_LOG_KEYS,
                                        &[__cgp_log_value_0 as &dyn LogValue],
                                    ),
                                },
                            },
                        );
                    }
                };
            }
            fn start() {
                {
                    static __CGP_LOG_SITE: LogSite = LogSite::new(
                        ::core::module_path!(),
                        ::core::module_path!(),
                        ::core::file!(),
                        ::core::line!(),
                    );
                    const __CGP_LOG_KEYS: &[&str; 0] = &[];
                    if <__Context__ as CanFilterLog<
                        LevelInfo,
                    >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                        <__Context__ as CanLog<
                            LevelInfo,
                            LogEvent<'_>,
                        >>::log(
                            LevelInfo,
                            LogEvent {
                                site: &__CGP_LOG_SITE,
                                message: ::core::format_args!("starting"),
                                fields: LogFields::new(__CGP_LOG_KEYS, &[]),
                            },
                        );
                    }
                };
            }
        }
        impl<__Context__> IsProviderFor<ServerComponent, __Context__, ()> for ServeAndLog
        where
            __Context__: CanFilterLog<LevelInfo>
                + for<'__log> CanLog<LevelInfo, LogEventWithContext<'__log, __Context__>>
                + for<'__log> CanLog<LevelInfo, LogEvent<'__log>>,
        {}
        ///Provider `ServeAndLog` for [`Server`].
        pub struct ServeAndLog;
        "#)
    }
}
