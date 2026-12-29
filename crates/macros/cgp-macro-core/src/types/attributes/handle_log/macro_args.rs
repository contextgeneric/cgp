//! The arguments of `#[handle_log]`'s magic macros, `log_trace!` to `log_error!` and
//! `log_any_level!`.
//!
//! A call takes an optional `target: "…",` first, then, for `log_any_level!`, the level and a `,`,
//! then the fields ended by a `;`, then the format string and its arguments:
//! `log_info!(target: "app", user_id = id, %peer, ?request; "Hello, {}!", name)`. A call without
//! fields omits the `;`. The parser splits the tokens once, at the first `;` outside any group, so a
//! `;` inside a block, a closure, or a string literal stays part of its field or argument. Each
//! field of a call takes its own key, so a call that repeats a key is rejected at compile time.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Expr, Ident, Lit, LitStr, Token};

/// The level a magic macro logs at, read from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogMacroLevel {
    /// `log_trace!`.
    Trace,
    /// `log_debug!`.
    Debug,
    /// `log_info!`.
    Info,
    /// `log_warn!`.
    Warn,
    /// `log_error!`.
    Error,
    /// `log_any_level!`, whose level is an `AnyLogLevel` value the call passes.
    Any,
}

impl LogMacroLevel {
    /// The level of the magic macro named `name`, or `None` for any other name.
    pub fn from_macro_name(name: &str) -> Option<Self> {
        match name {
            "log_trace" => Some(Self::Trace),
            "log_debug" => Some(Self::Debug),
            "log_info" => Some(Self::Info),
            "log_warn" => Some(Self::Warn),
            "log_error" => Some(Self::Error),
            "log_any_level" => Some(Self::Any),
            _ => None,
        }
    }

    /// The macro's name, as a user writes it.
    pub fn macro_name(self) -> &'static str {
        match self {
            Self::Trace => "log_trace",
            Self::Debug => "log_debug",
            Self::Info => "log_info",
            Self::Warn => "log_warn",
            Self::Error => "log_error",
            Self::Any => "log_any_level",
        }
    }
}

/// How a field records its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFieldKind {
    /// `key = expr`: the value's own `LogValue` impl.
    Value,
    /// `key = %expr` or `%key`: through `Display`, as `LogDisplay`.
    Display,
    /// `key = ?expr` or `?key`: through `Debug`, as `LogDebug`.
    Debug,
}

/// One field of a magic macro.
#[derive(Clone, Debug, PartialEq)]
pub struct LogField {
    /// The field's key, without a raw identifier's `r#`.
    pub key: Ident,
    /// How the value is recorded.
    pub kind: LogFieldKind,
    /// The value's expression; for `%key` and `?key`, the key as a path expression.
    pub value: Expr,
}

/// The parsed arguments of one magic macro call.
#[derive(Clone, Debug, PartialEq)]
pub struct LogMacroArgs {
    /// The `target: "…"` the call names, if any.
    pub target: Option<LitStr>,
    /// The level expression of `log_any_level!`; `None` for the other macros.
    pub level: Option<Expr>,
    /// The fields, in the order written.
    pub fields: Vec<LogField>,
    /// The format string and its arguments.
    pub message: Punctuated<Expr, Comma>,
}

impl LogMacroArgs {
    /// Parses the tokens of a magic macro call at `level`.
    ///
    /// `span` locates the errors that lack a token of their own, such as a missing message; the
    /// caller passes the span of the macro's delimiters.
    ///
    /// Postcondition: `Ok` holds the target, the level expression exactly when `level` is
    /// `LogMacroLevel::Any`, the fields in written order with no key twice, compared without a raw
    /// identifier's `r#`, and a message whose first argument is a string literal; every other input
    /// is `Err`, spanned on the offending token where it has one.
    pub fn parse(level: LogMacroLevel, tokens: TokenStream, span: Span) -> syn::Result<Self> {
        let name = level.macro_name();

        let (head, message) = split_at_semicolon(tokens);

        match message {
            Some((semi, message)) => {
                let (head, fields) =
                    (|input: ParseStream| parse_head_and_fields(input, level, semi, name))
                        .parse2(head)?;
                let message = parse_message(message, semi, name)?;
                Ok(Self {
                    target: head.target,
                    level: head.level,
                    fields,
                    message,
                })
            }
            None => {
                let (head, message) =
                    (|input: ParseStream| parse_head_and_message(input, level, span, name))
                        .parse2(head)?;
                Ok(Self {
                    target: head.target,
                    level: head.level,
                    fields: Vec::new(),
                    message,
                })
            }
        }
    }
}

/// Splits `tokens` at its first `;` outside any group, returning the `;`'s span and the tokens
/// after it, or `None` when it has none.
fn split_at_semicolon(tokens: TokenStream) -> (TokenStream, Option<(Span, TokenStream)>) {
    let mut before = Vec::new();
    let mut iter = tokens.into_iter();
    for token in iter.by_ref() {
        if let TokenTree::Punct(punct) = &token
            && punct.as_char() == ';'
        {
            return (
                before.into_iter().collect(),
                Some((punct.span(), iter.collect())),
            );
        }
        before.push(token);
    }
    (before.into_iter().collect(), None)
}

/// What a call writes before its fields or its message.
struct Head {
    target: Option<LitStr>,
    level: Option<Expr>,
}

/// The optional `target: "…",` and, for `log_any_level!`, the level and its `,`.
///
/// `end` locates the errors at the end of the head: the `;` when the call has one, which then
/// begins its fields, or the macro's delimiters when it has none, which then begins its message.
fn parse_head(
    input: ParseStream,
    level: LogMacroLevel,
    end: HeadEnd,
    name: &str,
) -> syn::Result<Head> {
    let target = if input.peek(Ident::peek_any)
        && input.fork().call(Ident::parse_any)? == "target"
        && input.peek2(Token![:])
        && !input.peek2(Token![::])
    {
        input.call(Ident::parse_any)?;
        input.parse::<Token![:]>()?;
        let target: Expr = input.parse()?;
        let Expr::Lit(syn::ExprLit {
            lit: Lit::Str(target),
            ..
        }) = target
        else {
            return Err(syn::Error::new_spanned(
                target,
                format!("`{name}!` expects its target to be a string literal"),
            ));
        };
        if input.is_empty() {
            return Err(end.missing("its target", name));
        }
        input.parse::<Token![,]>()?;
        Some(target)
    } else {
        None
    };

    let level_expr = if level == LogMacroLevel::Any {
        if input.is_empty() {
            return Err(syn::Error::new(
                end.span(),
                "`log_any_level!` needs a level of type `AnyLogLevel` before its message",
            ));
        }
        let level_expr: Expr = input.parse()?;
        if input.is_empty() {
            return Err(end.missing("its level", name));
        }
        input.parse::<Token![,]>()?;
        Some(level_expr)
    } else {
        None
    };

    Ok(Head {
        target,
        level: level_expr,
    })
}

/// Where a call's head ends, which decides what a call that stops after its head lacks.
#[derive(Clone, Copy)]
enum HeadEnd {
    /// The `;` that ends the fields, at this span.
    Fields(Span),
    /// The end of a call without fields, at the span of the macro's delimiters.
    Message(Span),
}

impl HeadEnd {
    fn span(self) -> Span {
        match self {
            Self::Fields(span) | Self::Message(span) => span,
        }
    }

    /// The rejection of a call that stops after `part`.
    fn missing(self, part: &str, name: &str) -> syn::Error {
        match self {
            Self::Fields(semi) => syn::Error::new(
                semi,
                format!(
                    "`{name}!` has no fields before this `;`; omit the `;` for a call without fields"
                ),
            ),
            Self::Message(span) => syn::Error::new(
                span,
                format!(
                    "`{name}!` needs a message after {part}: a format string and its arguments"
                ),
            ),
        }
    }
}

/// The head and the fields, before the `;` at `semi`.
fn parse_head_and_fields(
    input: ParseStream,
    level: LogMacroLevel,
    semi: Span,
    name: &str,
) -> syn::Result<(Head, Vec<LogField>)> {
    let head = parse_head(input, level, HeadEnd::Fields(semi), name)?;

    let fields = Punctuated::<LogField, Comma>::parse_terminated(input)?;
    if fields.is_empty() {
        return Err(syn::Error::new(
            semi,
            format!(
                "`{name}!` has no fields before this `;`; omit the `;` for a call without fields"
            ),
        ));
    }

    let fields: Vec<LogField> = fields.into_iter().collect();
    check_distinct_keys(&fields, name)?;

    Ok((head, fields))
}

/// Rejects a call whose fields repeat a key, on the key's second use.
///
/// Postcondition: `Ok` exactly when no two fields share a key.
fn check_distinct_keys(fields: &[LogField], name: &str) -> syn::Result<()> {
    for (index, field) in fields.iter().enumerate() {
        if fields[..index]
            .iter()
            .any(|earlier| earlier.key == field.key)
        {
            let key = &field.key;
            return Err(syn::Error::new(
                key.span(),
                format!("`{name}!` repeats the field key `{key}`; give each field its own key"),
            ));
        }
    }
    Ok(())
}

/// The head and the message of a call without fields.
fn parse_head_and_message(
    input: ParseStream,
    level: LogMacroLevel,
    span: Span,
    name: &str,
) -> syn::Result<(Head, Punctuated<Expr, Comma>)> {
    let head = parse_head(input, level, HeadEnd::Message(span), name)?;
    let message = Punctuated::<Expr, Comma>::parse_terminated(input)?;
    check_message(&message, span, name)?;
    Ok((head, message))
}

/// The message after the `;` at `semi`.
fn parse_message(
    tokens: TokenStream,
    semi: Span,
    name: &str,
) -> syn::Result<Punctuated<Expr, Comma>> {
    let message = Punctuated::<Expr, Comma>::parse_terminated.parse2(tokens)?;
    check_message(&message, semi, name)?;
    Ok(message)
}

/// Rejects a message that is missing or does not start with a string literal, before
/// `format_args!` reports it on the macro's call site.
fn check_message(message: &Punctuated<Expr, Comma>, span: Span, name: &str) -> syn::Result<()> {
    match message.first() {
        None => Err(syn::Error::new(
            span,
            format!("`{name}!` needs a message: a format string and its arguments"),
        )),
        Some(Expr::Lit(lit)) if matches!(lit.lit, Lit::Str(_)) => Ok(()),
        Some(first) => Err(syn::Error::new_spanned(
            first,
            format!("`{name}!` expects its message to start with a string literal"),
        )),
    }
}

impl syn::parse::Parse for LogField {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // `%key` and `?key`: the key names a variable in scope.
        if input.peek(Token![%]) || input.peek(Token![?]) {
            let kind = sigil(input)?;
            let key: Ident = input.parse()?;
            let value = Expr::Path(syn::ExprPath {
                attrs: Vec::new(),
                qself: None,
                path: key.clone().into(),
            });
            return Ok(Self {
                key: key.unraw(),
                kind,
                value,
            });
        }

        let key: Ident = input.parse().map_err(|error| {
            syn::Error::new(
                error.span(),
                "expected a field: `key = value`, `key = %value`, `key = ?value`, `%key`, or `?key`",
            )
        })?;

        if !input.peek(Token![=]) {
            return Err(syn::Error::new(
                key.span(),
                format!(
                    "expected `=` after the field key `{key}`; write `{key} = {key}`, `%{key}`, or `?{key}`"
                ),
            ));
        }
        input.parse::<Token![=]>()?;

        let kind = if input.peek(Token![%]) || input.peek(Token![?]) {
            sigil(input)?
        } else {
            LogFieldKind::Value
        };
        let value: Expr = input.parse()?;

        Ok(Self {
            key: key.unraw(),
            kind,
            value,
        })
    }
}

/// A `%` or a `?`.
fn sigil(input: ParseStream) -> syn::Result<LogFieldKind> {
    if input.peek(Token![%]) {
        input.parse::<Token![%]>()?;
        Ok(LogFieldKind::Display)
    } else {
        input.parse::<Token![?]>()?;
        Ok(LogFieldKind::Debug)
    }
}
