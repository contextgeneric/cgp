//! The `#[handle_log]` visitor, which rewrites the magic macros of a function body into calls of
//! `CanFilterLog` and of `CanLogWithContext` or `CanLog`.
//!
//! Each magic macro becomes a block that declares the call's `static LogSite` and the constant of
//! its field keys, asks `log_enabled`, and only then evaluates the fields and the message and calls
//! the logger, so a rejected call runs none of them. `L` is the level type the macro names, and
//! `EVENT` is `LogEvent { site, message: format_args!(…), fields: LogFields::new(KEYS, VALUES) }`.
//! A function with a receiver calls `log_with_context(CTX, LEVEL, EVENT)` of `CanLogWithContext`,
//! where `CTX` is `Borrow::<Self>::borrow(&self)`, and one without calls `log(LEVEL, EVENT)` of
//! `CanLog`:
//!
//! | Written | Level type `L` | Level value |
//! | --- | --- | --- |
//! | `log_trace!(…)` to `log_error!(…)` | `LevelTrace` to `LevelError` | the unit struct |
//! | `log_any_level!(level, …)` | `AnyLogLevel` | `level`, bound once as an `AnyLogLevel` |
//!
//! Each call adds two bounds on `Self`: `CanFilterLog<L>`, and either
//! `for<'__log> CanLogWithContext<L, LogEvent<'__log>>` with a receiver or
//! `for<'__log> CanLog<L, LogEvent<'__log>>` without one. A field `key = expr` binds `&(expr)`, and
//! `%` and `?` record it through `LogDisplay` and `LogDebug`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use proc_macro2::{Literal, Span, TokenStream, TokenTree};
use quote::{ToTokens, format_ident};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit_mut::{VisitMut, visit_block_mut, visit_expr_mut, visit_stmt_mut};
use syn::{
    Block, Expr, ExprBlock, ExprMacro, Item, LitStr, Macro, Receiver, Stmt, StmtMacro, Type,
    TypeParamBound,
};

use crate::exports::{
    AnyLogLevel, CanFilterLog, CanLog, CanLogWithContext, LevelDebug, LevelError, LevelInfo,
    LevelTrace, LevelWarn, LogDebug, LogDisplay, LogEvent, LogFields, LogSite, LogValue,
};
use crate::functions::override_synthesized_span_deep;
use crate::parse_internal;
use crate::types::attributes::{LogFieldKind, LogMacroArgs, LogMacroLevel};
use crate::visitors::QualifiedSelf;

/// The rejection for a magic macro left inside a macro body that does not parse as expressions.
const UNPARSABLE_MACRO_BODY: &str = "`#[handle_log]` cannot rewrite a magic macro inside this \
     macro, whose body is not a list of expressions; move the log call outside the macro";

/// Rewrites the magic macros in `body` and returns the `Self` bounds they need.
///
/// `qualified_self` is the type the expansion names as the context, and `receiver` is the
/// function's receiver, whose presence decides between `CanLogWithContext` and `CanLog`. A
/// nested item keeps its own magic macros, since it has its own `Self`.
///
/// Postcondition: every magic macro outside a nested item, including one inside another magic
/// macro's fields, level, or message, becomes the expansion the module's table gives for its level
/// and for `receiver`, under the attributes of the call; nothing else in `body` changes, except
/// that a macro body holding a magic macro is re-emitted from its parsed expressions.
/// Postcondition: the bounds are in the order of the calls that need them, a call coming after the
/// calls in its own arguments, the filter bound before the logger bound, and each bound appears
/// once.
/// Postcondition: `Err` combines every rejection in `body`, each spanned on its offending token.
pub fn desugar_log_handlers(
    qualified_self: &QualifiedSelf,
    receiver: Option<&Receiver>,
    body: &mut Block,
) -> syn::Result<Vec<TypeParamBound>> {
    let mut visitor = LogHandlingVisitor {
        qualified_self: qualified_self.clone(),
        has_receiver: receiver.is_some(),
        bounds: Vec::new(),
        errors: None,
    };

    visit_block_mut(&mut visitor, body);

    match visitor.errors {
        Some(errors) => Err(errors),
        None => Ok(visitor.bounds),
    }
}

/// The visitor that [`desugar_log_handlers`] runs.
pub struct LogHandlingVisitor {
    /// The type the expansion names as the context.
    pub qualified_self: QualifiedSelf,
    /// Whether the function has a receiver, so the call logs through `CanLogWithContext`.
    pub has_receiver: bool,
    /// The bounds the rewritten calls need, in order, without duplicates.
    pub bounds: Vec<TypeParamBound>,
    /// Every rejection so far, combined.
    pub errors: Option<syn::Error>,
}

impl VisitMut for LogHandlingVisitor {
    // A nested item has its own `Self` and `self`, so the visitor skips it, as the
    // `#[handle_error]` visitor does.
    fn visit_item_mut(&mut self, _item: &mut Item) {}

    fn visit_stmt_mut(&mut self, stmt: &mut Stmt) {
        // A magic macro in statement position parses as a statement macro; turn it into an
        // expression so `visit_expr_mut` rewrites it.
        if let Stmt::Macro(stmt_macro) = stmt
            && magic_level(&stmt_macro.mac).is_some()
        {
            let StmtMacro {
                attrs,
                mac,
                semi_token,
            } = stmt_macro.clone();
            *stmt = Stmt::Expr(Expr::Macro(ExprMacro { attrs, mac }), semi_token);
        }

        visit_stmt_mut(self, stmt);
    }

    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        if let Expr::Macro(expr_macro) = expr
            && let Some(level) = magic_level(&expr_macro.mac)
        {
            match self.desugar_macro(expr_macro, level) {
                Ok(replaced) => *expr = replaced,
                Err(error) => self.push_error(error),
            }
            return;
        }

        visit_expr_mut(self, expr);
    }

    fn visit_macro_mut(&mut self, mac: &mut Macro) {
        // A magic macro reaches here only in a position other than an expression or a statement,
        // where it stays as written, and the compiler reports it as an unknown macro.
        if magic_level(mac).is_some() {
            return;
        }

        let Some(magic) = find_magic_name(mac.tokens.clone()) else {
            return;
        };

        match mac.parse_body_with(Punctuated::<Expr, Comma>::parse_terminated) {
            Ok(mut args) => {
                for arg in args.iter_mut() {
                    self.visit_expr_mut(arg);
                }
                mac.tokens = args.into_token_stream();
            }
            Err(_) => self.push_error(syn::Error::new(magic.span(), UNPARSABLE_MACRO_BODY)),
        }
    }
}

impl LogHandlingVisitor {
    fn push_error(&mut self, error: syn::Error) {
        match &mut self.errors {
            Some(errors) => errors.combine(error),
            None => self.errors = Some(error),
        }
    }

    /// Adds `bound` unless it is already present, with its synthesized tokens on `span`, so the
    /// compiler's note on an unsatisfied bound points at the call that needs it.
    fn add_bound(&mut self, bound: TypeParamBound, span: Span) -> syn::Result<()> {
        let bound = override_synthesized_span_deep(span, &bound)?;
        if !self.bounds.contains(&bound) {
            self.bounds.push(bound);
        }
        Ok(())
    }

    /// One magic macro call at `level`: the block the module's table gives.
    fn desugar_macro(&mut self, expr_macro: &ExprMacro, level: LogMacroLevel) -> syn::Result<Expr> {
        let mac = &expr_macro.mac;
        let LogMacroArgs {
            target,
            level: mut level_expr,
            mut fields,
            mut message,
        } = LogMacroArgs::parse(level, mac.tokens.clone(), mac.delimiter.span().join())?;

        // Rewrite the magic macros inside the arguments first, so their bounds come first.
        if let Some(level_expr) = &mut level_expr {
            self.visit_expr_mut(level_expr);
        }
        for field in fields.iter_mut() {
            self.visit_expr_mut(&mut field.value);
        }
        for arg in message.iter_mut() {
            self.visit_expr_mut(arg);
        }

        let bang_span = mac.bang_token.span;
        let level_type = level_type(level)?;

        self.add_bound(parse_internal!(#CanFilterLog<#level_type>), bang_span)?;
        self.add_bound(self.logger_bound(&level_type)?, bang_span)?;

        let target: Expr = match target {
            Some(target) => parse_internal!(#target),
            None => parse_internal!(::core::module_path!()),
        };

        let keys: Vec<LitStr> = fields
            .iter()
            .map(|field| LitStr::new(&field.key.to_string(), field.key.span()))
            .collect();
        let key_count = Literal::usize_unsuffixed(keys.len());

        let value_idents: Vec<_> = (0..fields.len())
            .map(|index| format_ident!("__cgp_log_value_{}", index))
            .collect();
        let value_exprs = fields.iter().map(|field| &field.value);
        let recorded_values: Vec<Expr> = fields
            .iter()
            .zip(&value_idents)
            .map(|(field, ident)| -> syn::Result<Expr> {
                Ok(match field.kind {
                    LogFieldKind::Value => parse_internal!(#ident as &dyn #LogValue),
                    LogFieldKind::Display => {
                        parse_internal!(&#LogDisplay(#ident) as &dyn #LogValue)
                    }
                    LogFieldKind::Debug => parse_internal!(&#LogDebug(#ident) as &dyn #LogValue),
                })
            })
            .collect::<syn::Result<_>>()?;

        let (level_binding, level_value): (Option<Stmt>, Expr) = match level_expr {
            Some(level_expr) => (
                Some(parse_internal!(let __cgp_log_level: #AnyLogLevel = #level_expr;)),
                parse_internal!(__cgp_log_level),
            ),
            None => (None, parse_internal!(#level_type)),
        };

        let self_type = self.qualified_self.to_type()?;
        let event: Expr = parse_internal! {
            #LogEvent {
                site: &__CGP_LOG_SITE,
                message: ::core::format_args!(#message),
                fields: #LogFields::new(__CGP_LOG_KEYS, &[#(#recorded_values),*]),
            }
        };
        let log_call: Stmt = if self.has_receiver {
            parse_internal! {
                <#self_type as #CanLogWithContext<#level_type, #LogEvent<'_>>>::log_with_context(
                    ::core::borrow::Borrow::<#self_type>::borrow(&self),
                    #level_value,
                    #event,
                );
            }
        } else {
            parse_internal! {
                <#self_type as #CanLog<#level_type, #LogEvent<'_>>>::log(#level_value, #event);
            }
        };

        let block: ExprBlock = parse_internal! {
            {
                static __CGP_LOG_SITE: #LogSite = #LogSite::new(
                    #target,
                    ::core::module_path!(),
                    ::core::file!(),
                    ::core::line!(),
                );
                const __CGP_LOG_KEYS: &[&str; #key_count] = &[#(#keys),*];
                #level_binding
                if <#self_type as #CanFilterLog<#level_type>>::log_enabled(
                    &#level_value,
                    &__CGP_LOG_SITE,
                    __CGP_LOG_KEYS,
                ) {
                    #(let #value_idents = &(#value_exprs);)*
                    #log_call
                }
            }
        };

        let mut block = override_synthesized_span_deep(bang_span, &block)?;
        block.attrs = expr_macro.attrs.clone();
        Ok(Expr::Block(block))
    }

    /// `for<'__log> CanLogWithContext<L, LogEvent<'__log>>` with a receiver, or
    /// `for<'__log> CanLog<L, LogEvent<'__log>>` without one.
    fn logger_bound(&self, level_type: &Type) -> syn::Result<TypeParamBound> {
        if self.has_receiver {
            Ok(parse_internal!(
                for<'__log> #CanLogWithContext<#level_type, #LogEvent<'__log>>
            ))
        } else {
            Ok(parse_internal!(for<'__log> #CanLog<#level_type, #LogEvent<'__log>>))
        }
    }
}

/// The level type a magic macro at `level` names.
fn level_type(level: LogMacroLevel) -> syn::Result<Type> {
    Ok(match level {
        LogMacroLevel::Trace => parse_internal!(#LevelTrace),
        LogMacroLevel::Debug => parse_internal!(#LevelDebug),
        LogMacroLevel::Info => parse_internal!(#LevelInfo),
        LogMacroLevel::Warn => parse_internal!(#LevelWarn),
        LogMacroLevel::Error => parse_internal!(#LevelError),
        LogMacroLevel::Any => parse_internal!(#AnyLogLevel),
    })
}

/// The level of `mac` when it is a bare magic macro; a path such as `log::info!` or
/// `crate::log_info!` names another macro.
fn magic_level(mac: &Macro) -> Option<LogMacroLevel> {
    mac.path
        .get_ident()
        .and_then(|ident| LogMacroLevel::from_macro_name(&ident.to_string()))
}

/// The first bare magic macro name in `tokens`, at any depth: a magic name before a `!` and not
/// after a `:`.
fn find_magic_name(tokens: TokenStream) -> Option<proc_macro2::Ident> {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();

    for (index, tree) in trees.iter().enumerate() {
        match tree {
            TokenTree::Group(group) => {
                if let Some(found) = find_magic_name(group.stream()) {
                    return Some(found);
                }
            }
            TokenTree::Ident(ident) => {
                let previous = index.checked_sub(1).and_then(|i| trees.get(i));
                let next = trees.get(index + 1);
                let after_colon =
                    matches!(previous, Some(TokenTree::Punct(p)) if p.as_char() == ':');
                let before_bang = matches!(next, Some(TokenTree::Punct(p)) if p.as_char() == '!');

                if LogMacroLevel::from_macro_name(&ident.to_string()).is_some()
                    && !after_colon
                    && before_bang
                {
                    return Some(ident.clone());
                }
            }
            _ => {}
        }
    }

    None
}
