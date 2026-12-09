//! The `#[cgp_fn]` expansion of a `#[handle_log]` function with a static-level call that has a field
//! of each kind and a `log_any_level!` call with a target.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md (Snapshots).

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: each magic macro becomes a block that declares its `static LogSite` and its keys, asks
// `CanFilterLog` first, and only inside the `if` binds the fields, formats the message, and calls
// `CanLog` with a `LogEventWithContext` of the context; `log_any_level!` binds its level once
// before the filter; the `where` clause holds one filter and one logger bound per level used, in
// the calls' order, in one predicate before the implicit argument's `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[handle_log]
    pub fn report(&self, #[implicit] name: &str, level: AnyLogLevel, peer: (u8, u8)) {
        log_info!(user_id = 42u64, %name, ?peer; "hello {name}");
        log_any_level!(target: "app::audit", level, "at runtime");
    }

    expand_report(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `report` operation.
        pub trait Report {
            ///The `report` operation.
            fn report(&self, level: AnyLogLevel, peer: (u8, u8));
        }
        impl<__Context__> Report for __Context__
        where
            Self: CanFilterLog<LevelInfo>
                + for<'__log> CanLog<LevelInfo, LogEventWithContext<'__log, Self>>
                + CanFilterLog<AnyLogLevel>
                + for<'__log> CanLog<AnyLogLevel, LogEventWithContext<'__log, Self>>,
            Self: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value: ::core::convert::AsRef<str> + 'static,
            >,
        {
            fn report(&self, level: AnyLogLevel, peer: (u8, u8)) {
                let name: &str = ::core::convert::AsRef::as_ref(
                    HasField::get_field(
                        self,
                        ::core::marker::PhantomData::<
                            Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                        >,
                    ),
                );
                {
                    static __CGP_LOG_SITE: LogSite = LogSite::new(
                        ::core::module_path!(),
                        ::core::module_path!(),
                        ::core::file!(),
                        ::core::line!(),
                    );
                    const __CGP_LOG_KEYS: &[&str; 3] = &["user_id", "name", "peer"];
                    if <Self as CanFilterLog<
                        LevelInfo,
                    >>::log_enabled(&LevelInfo, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                        let __cgp_log_value_0 = &(42u64);
                        let __cgp_log_value_1 = &(name);
                        let __cgp_log_value_2 = &(peer);
                        <Self as CanLog<
                            LevelInfo,
                            LogEventWithContext<'_, Self>,
                        >>::log(
                            LevelInfo,
                            LogEventWithContext {
                                context: ::core::borrow::Borrow::<Self>::borrow(&self),
                                event: LogEvent {
                                    site: &__CGP_LOG_SITE,
                                    message: ::core::format_args!("hello {name}"),
                                    fields: LogFields::new(
                                        __CGP_LOG_KEYS,
                                        &[
                                            __cgp_log_value_0 as &dyn LogValue,
                                            &LogDisplay(__cgp_log_value_1) as &dyn LogValue,
                                            &LogDebug(__cgp_log_value_2) as &dyn LogValue,
                                        ],
                                    ),
                                },
                            },
                        );
                    }
                };
                {
                    static __CGP_LOG_SITE: LogSite = LogSite::new(
                        "app::audit",
                        ::core::module_path!(),
                        ::core::file!(),
                        ::core::line!(),
                    );
                    const __CGP_LOG_KEYS: &[&str; 0] = &[];
                    let __cgp_log_level: AnyLogLevel = level;
                    if <Self as CanFilterLog<
                        AnyLogLevel,
                    >>::log_enabled(&__cgp_log_level, &__CGP_LOG_SITE, __CGP_LOG_KEYS) {
                        <Self as CanLog<
                            AnyLogLevel,
                            LogEventWithContext<'_, Self>,
                        >>::log(
                            __cgp_log_level,
                            LogEventWithContext {
                                context: ::core::borrow::Borrow::<Self>::borrow(&self),
                                event: LogEvent {
                                    site: &__CGP_LOG_SITE,
                                    message: ::core::format_args!("at runtime"),
                                    fields: LogFields::new(__CGP_LOG_KEYS, &[]),
                                },
                            },
                        );
                    }
                };
            }
        }
        "#)
    }
}
