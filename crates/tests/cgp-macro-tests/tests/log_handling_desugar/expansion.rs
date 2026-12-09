//! Each magic macro, with and without a receiver and under both kinds of context type, becomes the
//! block and adds the bounds that the visitor's expansion table gives.

use cgp_macro_core::visitors::QualifiedSelf;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use super::{block_text, desugar, filter_bound, logger_bound};

/// The magic macros, each with the level type its expansion names.
fn macros() -> Vec<(TokenStream, TokenStream)> {
    vec![
        (quote!(log_trace), quote!(::cgp::macro_prelude::LevelTrace)),
        (quote!(log_debug), quote!(::cgp::macro_prelude::LevelDebug)),
        (quote!(log_info), quote!(::cgp::macro_prelude::LevelInfo)),
        (quote!(log_warn), quote!(::cgp::macro_prelude::LevelWarn)),
        (quote!(log_error), quote!(::cgp::macro_prelude::LevelError)),
    ]
}

/// The context types: `Self`, as `#[cgp_fn]` passes it, and the one `#[cgp_impl]` passes without a
/// `for` clause.
fn contexts() -> Vec<(QualifiedSelf, TokenStream)> {
    vec![
        (QualifiedSelf::SelfType, quote!(Self)),
        (
            QualifiedSelf::Type(parse_quote!(__Context__)),
            quote!(__Context__),
        ),
    ]
}

/// The `log` call's level argument, detail type, and detail, by the module's table.
fn call(
    ctx: &TokenStream,
    level_type: &TokenStream,
    level_value: &TokenStream,
    has_receiver: bool,
    message: TokenStream,
    values: TokenStream,
) -> TokenStream {
    let event = quote! {
        ::cgp::macro_prelude::LogEvent {
            site: &__CGP_LOG_SITE,
            message: ::core::format_args!(#message),
            fields: ::cgp::macro_prelude::LogFields::new(__CGP_LOG_KEYS, &[#values]),
        }
    };
    if has_receiver {
        quote! {
            <#ctx as ::cgp::macro_prelude::CanLog<#level_type, ::cgp::macro_prelude::LogEventWithContext<'_, #ctx>>>::log(
                #level_value,
                ::cgp::macro_prelude::LogEventWithContext {
                    context: ::core::borrow::Borrow::<#ctx>::borrow(&self),
                    event: #event,
                }
            );
        }
    } else {
        quote! {
            <#ctx as ::cgp::macro_prelude::CanLog<#level_type, ::cgp::macro_prelude::LogEvent<'_>>>::log(
                #level_value,
                #event
            );
        }
    }
}

// Property: for all five static-level macros, both receivers, and both context types, a call with
// one field of each kind becomes the table's block: the site and keys first, the filter check, and
// inside it the field bindings and the `log` call with the detail the receiver picks; the call adds
// the filter bound and then the logger bound.
#[test]
fn static_level_macros_expand_as_the_table_gives() {
    for (name, level_type) in macros() {
        for (qualified_self, ctx) in contexts() {
            for has_receiver in [true, false] {
                let receiver = if has_receiver { "&self" } else { "" };
                let body = quote!({
                    #name!(user_id = id, %peer, request = ?req; "Hello, {}!", name);
                });

                let (actual, bounds) = desugar(&qualified_self, receiver, body);

                let log_call = call(
                    &ctx,
                    &level_type,
                    &level_type,
                    has_receiver,
                    quote!("Hello, {}!", name),
                    quote! {
                        __cgp_log_value_0 as &dyn ::cgp::macro_prelude::LogValue,
                        &::cgp::macro_prelude::LogDisplay(__cgp_log_value_1) as &dyn ::cgp::macro_prelude::LogValue,
                        &::cgp::macro_prelude::LogDebug(__cgp_log_value_2) as &dyn ::cgp::macro_prelude::LogValue
                    },
                );
                let expected = block_text(quote!({
                    {
                        static __CGP_LOG_SITE: ::cgp::macro_prelude::LogSite = ::cgp::macro_prelude::LogSite::new(
                            ::core::module_path!(),
                            ::core::module_path!(),
                            ::core::file!(),
                            ::core::line!(),
                        );
                        const __CGP_LOG_KEYS: &[&str; 3] = &["user_id", "peer", "request"];
                        if <#ctx as ::cgp::macro_prelude::CanFilterLog<#level_type>>::log_enabled(
                            &#level_type,
                            &__CGP_LOG_SITE,
                            __CGP_LOG_KEYS,
                        ) {
                            let __cgp_log_value_0 = &(id);
                            let __cgp_log_value_1 = &(peer);
                            let __cgp_log_value_2 = &(req);
                            #log_call
                        }
                    };
                }));

                let context = format!("{name}, {ctx}, receiver {has_receiver}");
                assert_eq!(actual, expected, "{context}");
                assert_eq!(
                    bounds,
                    vec![
                        filter_bound(level_type.clone()),
                        logger_bound(level_type.clone(), has_receiver),
                    ],
                    "{context}",
                );
            }
        }
    }
}

// Property: `log_any_level!` binds its level once, as an `AnyLogLevel`, before the filter, passes
// the binding to both calls, and names `AnyLogLevel` in its bounds; a target replaces the site's
// first `module_path!()`, and a call without fields declares an empty key list and binds nothing.
#[test]
fn any_level_binds_its_level_once_and_target_names_the_site() {
    for (qualified_self, ctx) in contexts() {
        for has_receiver in [true, false] {
            let receiver = if has_receiver { "&self" } else { "" };
            let body = quote!({ log_any_level!(target: "app::db", self.level(), "at {}", 1) });

            let (actual, bounds) = desugar(&qualified_self, receiver, body);

            let any = quote!(::cgp::macro_prelude::AnyLogLevel);
            let log_call = call(
                &ctx,
                &any,
                &quote!(__cgp_log_level),
                has_receiver,
                quote!("at {}", 1),
                quote!(),
            );
            let expected = block_text(quote!({
                {
                    static __CGP_LOG_SITE: ::cgp::macro_prelude::LogSite = ::cgp::macro_prelude::LogSite::new(
                        "app::db",
                        ::core::module_path!(),
                        ::core::file!(),
                        ::core::line!(),
                    );
                    const __CGP_LOG_KEYS: &[&str; 0] = &[];
                    let __cgp_log_level: ::cgp::macro_prelude::AnyLogLevel = self.level();
                    if <#ctx as ::cgp::macro_prelude::CanFilterLog<#any>>::log_enabled(
                        &__cgp_log_level,
                        &__CGP_LOG_SITE,
                        __CGP_LOG_KEYS,
                    ) {
                        #log_call
                    }
                }
            }));

            let context = format!("{ctx}, receiver {has_receiver}");
            assert_eq!(actual, expected, "{context}");
            assert_eq!(
                bounds,
                vec![filter_bound(any.clone()), logger_bound(any, has_receiver)],
                "{context}",
            );
        }
    }
}
