//! Each magic method, under every receiver form and both kinds of context type, becomes the
//! expression and adds the bounds that the visitor's expansion table gives.

use cgp_macro_core::visitors::QualifiedSelf;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use super::{block_text, desugar, message_bound, raise_bound};

/// Every receiver a method may take, and none.
const RECEIVERS: [&str; 8] = [
    "&self",
    "&mut self",
    "self",
    "mut self",
    "self: &Self",
    "self: Box<Self>",
    "&'a self",
    "",
];

/// The forms of a magic method.
#[derive(Clone, Copy, Debug)]
pub enum Form {
    RaiseMacro,
    RaiseMacroInExpr,
    Raise,
    RaiseTyped,
    Wrap,
    RaiseAndWrap,
    RaiseAndWrapTyped,
}

/// Every form.
pub const FORMS: [Form; 7] = [
    Form::RaiseMacro,
    Form::RaiseMacroInExpr,
    Form::Raise,
    Form::RaiseTyped,
    Form::Wrap,
    Form::RaiseAndWrap,
    Form::RaiseAndWrapTyped,
];

/// The context types: `Self`, as `#[cgp_fn]` passes it, and two types `#[cgp_impl]` may pass.
fn contexts() -> Vec<(QualifiedSelf, TokenStream)> {
    vec![
        (QualifiedSelf::SelfType, quote!(Self)),
        (
            QualifiedSelf::Type(parse_quote!(__Context__)),
            quote!(__Context__),
        ),
        (QualifiedSelf::Type(parse_quote!(App<T>)), quote!(App<T>)),
    ]
}

/// `form` as an author writes it.
pub fn written(form: Form) -> TokenStream {
    match form {
        Form::RaiseMacro => quote!(raise_error!("failed: {}", code)),
        Form::RaiseMacroInExpr => quote!(Err(raise_error!("failed: {}", code))),
        Form::Raise => quote!(load().raise_error()),
        Form::RaiseTyped => quote!(load().raise_error::<io::Error>()),
        Form::Wrap => quote!(load().wrap_error("loading {}", path)),
        Form::RaiseAndWrap => quote!(load().raise_and_wrap_error("loading {}", path)),
        Form::RaiseAndWrapTyped => {
            quote!(load().raise_and_wrap_error::<io::Error>("loading {}", path))
        }
    }
}

/// The table's `MSG`.
fn message(args: TokenStream) -> TokenStream {
    quote!(::cgp::macro_prelude::FormattedArguments::new(
        ::core::format_args!(#args)
    ))
}

/// The table's `RAISE(error)` of the source type `source`.
fn raise(
    context: &TokenStream,
    has_receiver: bool,
    source: TokenStream,
    error: TokenStream,
) -> TokenStream {
    if has_receiver {
        quote!(<#context as ::cgp::macro_prelude::CanRaiseErrorWithContext<#source>>::raise_error_with_context(
            ::core::borrow::Borrow::<#context>::borrow(&self),
            #error
        ))
    } else {
        quote!(<#context as ::cgp::macro_prelude::CanRaiseError<#source>>::raise_error(#error))
    }
}

/// The table's `WRAP(error, detail)`.
fn wrap(
    context: &TokenStream,
    has_receiver: bool,
    error: TokenStream,
    detail: TokenStream,
) -> TokenStream {
    if has_receiver {
        quote!(<#context as ::cgp::macro_prelude::CanWrapErrorWithContext<_>>::wrap_error_with_context(
            ::core::borrow::Borrow::<#context>::borrow(&self),
            #error,
            #detail
        ))
    } else {
        quote!(<#context as ::cgp::macro_prelude::CanWrapError<_>>::wrap_error(#error, #detail))
    }
}

/// The table's `match`, calling `on_error` with the error.
fn on_error(receiver: TokenStream, on_error: TokenStream) -> TokenStream {
    quote!(match #receiver {
        ::core::result::Result::Ok(__value__) => ::core::result::Result::Ok(__value__),
        ::core::result::Result::Err(__error__) => ::core::result::Result::Err(#on_error),
    })
}

/// The expression the table gives for `form`.
pub fn expected(form: Form, context: &TokenStream, has_receiver: bool) -> TokenStream {
    let raise_message = || {
        raise(
            context,
            has_receiver,
            quote!(_),
            message(quote!("failed: {}", code)),
        )
    };
    let wrap_message = |error: TokenStream| {
        wrap(
            context,
            has_receiver,
            error,
            message(quote!("loading {}", path)),
        )
    };

    match form {
        Form::RaiseMacro => raise_message(),
        Form::RaiseMacroInExpr => {
            let raised = raise_message();
            quote!(Err(#raised))
        }
        Form::Raise => on_error(
            quote!(load()),
            raise(context, has_receiver, quote!(_), quote!(__error__)),
        ),
        Form::RaiseTyped => on_error(
            quote!(load()),
            raise(context, has_receiver, quote!(io::Error), quote!(__error__)),
        ),
        Form::Wrap => on_error(quote!(load()), wrap_message(quote!(__error__))),
        Form::RaiseAndWrap => on_error(
            quote!(load()),
            wrap_message(raise(context, has_receiver, quote!(_), quote!(__error__))),
        ),
        Form::RaiseAndWrapTyped => on_error(
            quote!(load()),
            wrap_message(raise(
                context,
                has_receiver,
                quote!(io::Error),
                quote!(__error__),
            )),
        ),
    }
}

/// The bounds the table gives for `form`, in order.
pub fn expected_bounds(form: Form, has_receiver: bool) -> Vec<String> {
    let wrap = || message_bound("CanWrapError", has_receiver);
    match form {
        Form::RaiseMacro | Form::RaiseMacroInExpr => {
            vec![message_bound("CanRaiseError", has_receiver)]
        }
        Form::Raise => vec![],
        Form::RaiseTyped => vec![raise_bound(quote!(io::Error), has_receiver)],
        Form::Wrap | Form::RaiseAndWrap => vec![wrap()],
        Form::RaiseAndWrapTyped => vec![raise_bound(quote!(io::Error), has_receiver), wrap()],
    }
}

// Property: the first two postconditions of `desugar_error_handlers`, for every magic-method form,
// every receiver form, and both `QualifiedSelf` variants.
// Concern: `#[cgp_impl]` passes its context type where `#[cgp_fn]` passes `Self`; without the
// `QualifiedSelf::Type` cases every other case could pass while that form is wrong.
// Handled: every generated call and borrow of the context names it through `QualifiedSelf`; only
// the bounds name `Self`, which `#[cgp_impl]`'s provider rewrite replaces with the context.
// Concern: `raise_error!` at a body's tail parses as a statement macro, not an expression, so it is
// checked both there and inside an expression.
// Handled: `visit_stmt_mut` turns a `raise_error!` statement macro into an expression statement
// before `visit_expr_mut` rewrites it.
#[test]
fn every_magic_method_expands_as_the_table_gives() {
    for (qualified_self, context) in contexts() {
        for receiver in RECEIVERS {
            for form in FORMS {
                let has_receiver = !receiver.is_empty();
                let body = written(form);
                let (actual, bounds) = desugar(&qualified_self, receiver, quote!({ #body }));

                let expected_body = expected(form, &context, has_receiver);
                assert_eq!(
                    actual,
                    block_text(quote!({ #expected_body })),
                    "expansion of {form:?} with receiver `{receiver}` and context `{context}`",
                );
                assert_eq!(
                    bounds,
                    expected_bounds(form, has_receiver),
                    "bounds of {form:?} with receiver `{receiver}` and context `{context}`",
                );
            }
        }
    }
}
