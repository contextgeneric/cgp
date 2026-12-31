//! The `#[handle_error]` visitor, which rewrites the magic methods of a function body into calls of
//! `CanRaiseErrorWithContext` and `CanWrapErrorWithContext` in a function with a receiver, and of
//! `CanRaiseError` and `CanWrapError` in one without.
//!
//! Each magic method becomes an inline `match`, or a direct call for `raise_error!`, so a message's
//! arguments run only on the error path, inside the function's own body, where `.await` and `?`
//! keep their meaning. `MSG` stands for `FormattedArguments::new(format_args!(…))`. Without a
//! receiver, `RAISE(x)` is `<Self as CanRaiseError<_>>::raise_error(x)` and `WRAP(e, d)` is
//! `<Self as CanWrapError<_>>::wrap_error(e, d)`; with one, they are
//! `<Self as CanRaiseErrorWithContext<_>>::raise_error_with_context(CTX, x)` and
//! `<Self as CanWrapErrorWithContext<_>>::wrap_error_with_context(CTX, e, d)`, where `CTX` is
//! `Borrow::<Self>::borrow(&self)`:
//!
//! | Written | Expands to | Bound on `Self` |
//! | --- | --- | --- |
//! | `raise_error!("fmt", …)` | `RAISE(MSG)` | the raise trait of the message type |
//! | `expr.raise_error()` | `match expr { Ok(v) => Ok(v), Err(e) => Err(RAISE(e)) }` | none |
//! | `expr.raise_error::<E>()` | the same, with the raise trait of `E` | the raise trait of `E` |
//! | `expr.wrap_error("fmt", …)` | the same `match`, calling `WRAP(e, MSG)` | the wrap trait of the message type |
//! | `expr.raise_and_wrap_error::<E>("fmt", …)` | the `wrap_error` `match`, raising `e` as `E` first | both |
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/magic_calls.md.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote_spanned};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Comma;
use syn::visit_mut::{VisitMut, visit_block_mut, visit_expr_mut, visit_stmt_mut};
use syn::{
    Block, Expr, ExprCall, ExprMacro, ExprMatch, ExprMethodCall, GenericArgument, Ident, Item, Lit,
    Macro, Receiver, Stmt, StmtMacro, Type, TypeParamBound, parse2,
};

use crate::exports::{
    CanRaiseError, CanRaiseErrorWithContext, CanWrapError, CanWrapErrorWithContext,
    FormattedArguments,
};
use crate::functions::{override_synthesized_span_deep, respan_token_trees};
use crate::parse_internal;

/// The names of the magic methods, written as method calls.
const MAGIC_METHODS: [&str; 3] = ["raise_error", "wrap_error", "raise_and_wrap_error"];

/// The rejection for a magic method left inside a macro body that does not parse as expressions.
const UNPARSABLE_MACRO_BODY: &str = "`#[handle_error]` cannot rewrite a magic method inside this \
     macro, whose body is not a list of expressions; bind the result to a variable outside the \
     macro first";

/// Rewrites the magic methods in `body` and returns the `Self` bounds they need.
///
/// `qualified_self` is the type the expansion names as the context, and `receiver` is the
/// function's receiver, whose presence decides between the traits with a context and the plain
/// ones. A nested item keeps its own magic methods, since it has its own `Self`.
///
/// Postcondition: every magic-method call outside a nested item becomes the expansion the module's
/// table gives for its form and for `receiver`, under the attributes of the call; nothing else in
/// `body` changes, except that a macro body holding a magic method is re-emitted from its parsed
/// expressions.
/// Postcondition: the bounds are in the order of the calls that need them, a call coming after the
/// calls in its receiver and arguments, and each bound appears once.
/// Postcondition: `Err` combines every rejection in `body`, each spanned on its offending token.
pub fn desugar_error_handlers(
    qualified_self: &QualifiedSelf,
    receiver: Option<&Receiver>,
    body: &mut Block,
) -> syn::Result<Vec<TypeParamBound>> {
    let mut visitor = ErrorHandlingVisitor {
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

/// The type a magic method's expansion names as the context.
#[derive(Clone, Debug, PartialEq)]
pub enum QualifiedSelf {
    /// `Self`, as in a `#[cgp_fn]` function.
    SelfType,
    /// The context type of a `#[cgp_impl]` provider, emitted in place of `Self`.
    Type(Box<Type>),
}

impl QualifiedSelf {
    /// The type, as written.
    pub fn to_type(&self) -> syn::Result<Type> {
        match self {
            Self::SelfType => Ok(parse_internal!(Self)),
            Self::Type(ty) => Ok((**ty).clone()),
        }
    }

    /// The type with every token on `span`.
    pub fn respanned(&self, span: Span) -> syn::Result<Type> {
        match self {
            Self::SelfType => parse2(quote_spanned!(span=> Self)),
            Self::Type(ty) => parse2(respan_token_trees(ty.to_token_stream(), &mut |_| {
                Some(span)
            })),
        }
    }
}

/// The visitor that [`desugar_error_handlers`] runs.
pub struct ErrorHandlingVisitor {
    /// The type the expansion names as the context.
    pub qualified_self: QualifiedSelf,
    /// Whether the function has a receiver, so each call goes through the traits with a context.
    pub has_receiver: bool,
    /// The bounds the rewritten calls need, in order, without duplicates.
    pub bounds: Vec<TypeParamBound>,
    /// Every rejection so far, combined.
    pub errors: Option<syn::Error>,
}

impl VisitMut for ErrorHandlingVisitor {
    // A nested item has its own `Self` and `self`, so the visitor skips it, as the `replace_self`
    // visitors do.
    fn visit_item_mut(&mut self, _item: &mut Item) {}

    fn visit_stmt_mut(&mut self, stmt: &mut Stmt) {
        // `raise_error!(…)` in statement position, such as a body's tail, parses as a statement
        // macro; turn it into an expression so `visit_expr_mut` rewrites it.
        if let Stmt::Macro(stmt_macro) = stmt
            && is_raise_error_macro(&stmt_macro.mac)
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
        // Rewrite the calls inside the receiver and the arguments first.
        visit_expr_mut(self, expr);

        match self.desugar(expr) {
            Ok(Some(replaced)) => *expr = replaced,
            Ok(None) => {}
            Err(error) => self.push_error(error),
        }
    }

    fn visit_macro_mut(&mut self, mac: &mut Macro) {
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

impl ErrorHandlingVisitor {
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

    fn desugar(&mut self, expr: &Expr) -> syn::Result<Option<Expr>> {
        match expr {
            Expr::MethodCall(call) if call.method == "raise_error" => {
                self.desugar_raise_method(call).map(Some)
            }
            Expr::MethodCall(call) if call.method == "wrap_error" => {
                self.desugar_wrap_method(call).map(Some)
            }
            Expr::MethodCall(call) if call.method == "raise_and_wrap_error" => {
                self.desugar_raise_and_wrap_method(call).map(Some)
            }
            Expr::Macro(expr_macro) if is_raise_error_macro(&expr_macro.mac) => {
                self.desugar_raise_macro(expr_macro).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// `raise_error!("fmt", …)`: a direct call raising the message.
    fn desugar_raise_macro(&mut self, expr_macro: &ExprMacro) -> syn::Result<Expr> {
        let mac = &expr_macro.mac;
        let args = mac
            .parse_body_with(Punctuated::<Expr, Comma>::parse_terminated)
            .map_err(|_| {
                syn::Error::new(
                    mac.delimiter.span().join(),
                    "`raise_error!` takes a format string and its arguments, as `format!` does",
                )
            })?;
        check_message(&args, mac.delimiter.span().join(), "raise_error!")?;

        let name_span = mac.path.span();
        let bang_span = mac.bang_token.span;

        self.add_bound(self.raise_message_bound()?, bang_span)?;

        let self_type = self.qualified_self.respanned(name_span)?;
        let message = message(&args)?;
        let source = parse_internal!(_);
        let call = self.raise_call(&self_type, &source, name_span, &message)?;

        let mut call = override_synthesized_span_deep(bang_span, &call)?;
        call.attrs = expr_macro.attrs.clone();
        Ok(Expr::Call(call))
    }

    /// `expr.raise_error()`, with or without a source type.
    fn desugar_raise_method(&mut self, call: &ExprMethodCall) -> syn::Result<Expr> {
        if !call.args.is_empty() {
            return Err(syn::Error::new_spanned(
                &call.args,
                "`.raise_error()` takes no message; use `.raise_and_wrap_error(\"…\")` to add one",
            ));
        }

        let dot_span = call.dot_token.span;
        let name_span = call.method.span();

        let source = self.source_type(call)?;
        if let Some(source) = &source {
            self.add_bound(raise_bound(self.has_receiver, source)?, dot_span)?;
        }
        let source = source_or_infer(source)?;

        let self_type = self.qualified_self.respanned(name_span)?;
        let error: Expr = parse_internal!(__error__);
        let raised = self.raise_call(&self_type, &source, name_span, &error)?;

        error_arm_match(call, &raised)
    }

    /// `expr.wrap_error("fmt", …)`: wraps the error with the message.
    fn desugar_wrap_method(&mut self, call: &ExprMethodCall) -> syn::Result<Expr> {
        if let Some(turbofish) = &call.turbofish {
            return Err(syn::Error::new_spanned(
                turbofish,
                "`.wrap_error()` takes no type argument; use `.raise_and_wrap_error::<E>(\"…\")` \
                 to raise a source error first",
            ));
        }
        check_message(&call.args, call.paren_token.span.join(), ".wrap_error()")?;

        let dot_span = call.dot_token.span;
        let name_span = call.method.span();

        self.add_bound(self.wrap_message_bound()?, dot_span)?;

        let self_type = self.qualified_self.respanned(name_span)?;
        let message = message(&call.args)?;
        let error: Expr = parse_internal!(__error__);
        let wrapped = self.wrap_call(&self_type, name_span, &error, &message)?;

        error_arm_match(call, &wrapped)
    }

    /// `expr.raise_and_wrap_error::<E>("fmt", …)`: raises the error as `E`, then wraps it.
    fn desugar_raise_and_wrap_method(&mut self, call: &ExprMethodCall) -> syn::Result<Expr> {
        let source = self.source_type(call)?;
        check_message(
            &call.args,
            call.paren_token.span.join(),
            ".raise_and_wrap_error()",
        )?;

        let dot_span = call.dot_token.span;
        let name_span = call.method.span();

        if let Some(source) = &source {
            self.add_bound(raise_bound(self.has_receiver, source)?, dot_span)?;
        }
        self.add_bound(self.wrap_message_bound()?, dot_span)?;
        let source = source_or_infer(source)?;

        // The outer call is the one the user named, so it takes the name's spans; the inner raise
        // stays synthesized and moves onto the `.`.
        let self_type = self.qualified_self.respanned(name_span)?;
        let inner_self_type = self.qualified_self.to_type()?;
        let message = message(&call.args)?;
        let error: Expr = parse_internal!(__error__);
        let raised = self.raise_call(&inner_self_type, &source, Span::call_site(), &error)?;
        let wrapped = self.wrap_call(&self_type, name_span, &Expr::Call(raised), &message)?;

        error_arm_match(call, &wrapped)
    }

    /// The source type of `.raise_error::<E>()` or `.raise_and_wrap_error::<E>()`, if written.
    fn source_type(&self, call: &ExprMethodCall) -> syn::Result<Option<Type>> {
        let Some(turbofish) = &call.turbofish else {
            return Ok(None);
        };

        let mut args = turbofish.args.iter();
        let Some(first) = args.next() else {
            return Err(syn::Error::new_spanned(
                turbofish,
                "expected one source error type in the turbofish",
            ));
        };
        if let Some(second) = args.next() {
            return Err(syn::Error::new_spanned(
                second,
                "expected one source error type in the turbofish, found more",
            ));
        }

        match first {
            GenericArgument::Type(Type::Infer(_)) => Err(syn::Error::new_spanned(
                first,
                "the source error type cannot be `_`, since it becomes a `where` bound; name the \
                 type, or omit the turbofish and list the type in `#[handle_error(...)]`",
            )),
            GenericArgument::Type(source) => Ok(Some(source.clone())),
            other => Err(syn::Error::new_spanned(
                other,
                "expected a source error type in the turbofish",
            )),
        }
    }

    /// `CTX`: the function's receiver, borrowed as the context.
    fn context(&self) -> syn::Result<Expr> {
        let context_type = self.qualified_self.to_type()?;
        Ok(parse_internal! {
            ::core::borrow::Borrow::<#context_type>::borrow(&self)
        })
    }

    /// `RAISE(error)` with the source type `source`: the raise with a context when the function
    /// has a receiver, and the plain raise otherwise, with the method's name on `name_span`.
    fn raise_call(
        &self,
        self_type: &Type,
        source: &Type,
        name_span: Span,
        error: &Expr,
    ) -> syn::Result<ExprCall> {
        if self.has_receiver {
            let method = Ident::new("raise_error_with_context", name_span);
            let context = self.context()?;
            Ok(parse_internal! {
                <#self_type as #CanRaiseErrorWithContext<#source>>::#method(#context, #error)
            })
        } else {
            let method = Ident::new("raise_error", name_span);
            Ok(parse_internal! {
                <#self_type as #CanRaiseError<#source>>::#method(#error)
            })
        }
    }

    /// `WRAP(error, detail)`: the wrap with a context when the function has a receiver, and the
    /// plain wrap otherwise, with the method's name on `name_span`.
    fn wrap_call(
        &self,
        self_type: &Type,
        name_span: Span,
        error: &Expr,
        detail: &Expr,
    ) -> syn::Result<ExprCall> {
        if self.has_receiver {
            let method = Ident::new("wrap_error_with_context", name_span);
            let context = self.context()?;
            Ok(parse_internal! {
                <#self_type as #CanWrapErrorWithContext<_>>::#method(#context, #error, #detail)
            })
        } else {
            let method = Ident::new("wrap_error", name_span);
            Ok(parse_internal! {
                <#self_type as #CanWrapError<_>>::#method(#error, #detail)
            })
        }
    }

    fn raise_message_bound(&self) -> syn::Result<TypeParamBound> {
        let message: Type = parse_internal!(#FormattedArguments<'__message>);
        if self.has_receiver {
            Ok(parse_internal!(for<'__message> #CanRaiseErrorWithContext<#message>))
        } else {
            Ok(parse_internal!(for<'__message> #CanRaiseError<#message>))
        }
    }

    fn wrap_message_bound(&self) -> syn::Result<TypeParamBound> {
        let message: Type = parse_internal!(#FormattedArguments<'__message>);
        if self.has_receiver {
            Ok(parse_internal!(for<'__message> #CanWrapErrorWithContext<#message>))
        } else {
            Ok(parse_internal!(for<'__message> #CanWrapError<#message>))
        }
    }
}

/// The message of a magic method: `FormattedArguments::new(format_args!(args))`.
fn message(args: &Punctuated<Expr, Comma>) -> syn::Result<Expr> {
    Ok(parse_internal! {
        #FormattedArguments::new(::core::format_args!(#args))
    })
}

/// The bound a raise of `source` needs: the raise trait with a context when the function has a
/// receiver, and the plain one otherwise.
pub fn raise_bound(has_receiver: bool, source: &Type) -> syn::Result<TypeParamBound> {
    if has_receiver {
        Ok(parse_internal!(#CanRaiseErrorWithContext<#source>))
    } else {
        Ok(parse_internal!(#CanRaiseError<#source>))
    }
}

/// The `match` that replaces `call`: `match receiver { Ok(v) => Ok(v), Err(__error__) =>
/// Err(on_error) }`. The receiver is set on the parsed `match`, so printing it adds the
/// parentheses a struct literal needs.
///
/// Postcondition: the `match` has the attributes of `call`, and its synthesized tokens have the
/// span of the `.`.
fn error_arm_match(call: &ExprMethodCall, on_error: &ExprCall) -> syn::Result<Expr> {
    let mut expr: ExprMatch = parse_internal! {
        match __receiver__ {
            ::core::result::Result::Ok(__value__) => ::core::result::Result::Ok(__value__),
            ::core::result::Result::Err(__error__) => ::core::result::Result::Err(#on_error),
        }
    };
    expr.expr = call.receiver.clone();

    let mut expr = override_synthesized_span_deep(call.dot_token.span, &expr)?;
    expr.attrs = call.attrs.clone();
    Ok(Expr::Match(expr))
}

/// The written source type, or `_` for the compiler to infer.
fn source_or_infer(source: Option<Type>) -> syn::Result<Type> {
    match source {
        Some(source) => Ok(source),
        None => Ok(parse_internal!(_)),
    }
}

/// Rejects a message that is missing or does not start with a string literal, before
/// `format_args!` reports it on the macro's call site.
fn check_message(args: &Punctuated<Expr, Comma>, span: Span, form: &str) -> syn::Result<()> {
    match args.first() {
        None => Err(syn::Error::new(
            span,
            format!("`{form}` needs a message: a format string and its arguments"),
        )),
        Some(Expr::Lit(lit)) if matches!(lit.lit, Lit::Str(_)) => Ok(()),
        Some(first) => Err(syn::Error::new_spanned(
            first,
            format!("`{form}` expects its message to start with a string literal"),
        )),
    }
}

/// Whether `mac` is a bare `raise_error!`; a path such as `crate::raise_error!` names the user's
/// own macro.
fn is_raise_error_macro(mac: &Macro) -> bool {
    mac.path
        .get_ident()
        .is_some_and(|ident| ident == "raise_error")
}

/// The first magic name in `tokens`, at any depth: a magic method's name after a `.`, or a bare
/// `raise_error` before a `!`.
fn find_magic_name(tokens: TokenStream) -> Option<Ident> {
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
                let after =
                    |c: char| matches!(previous, Some(TokenTree::Punct(p)) if p.as_char() == c);

                let is_method = after('.') && MAGIC_METHODS.iter().any(|name| ident == name);
                let is_macro = ident == "raise_error"
                    && !after(':')
                    && matches!(next, Some(TokenTree::Punct(p)) if p.as_char() == '!');

                if is_method || is_macro {
                    return Some(ident.clone());
                }
            }
            _ => {}
        }
    }

    None
}
