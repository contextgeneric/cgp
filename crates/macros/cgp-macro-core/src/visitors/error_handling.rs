use std::collections::HashSet;

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Plus;
use syn::visit_mut::{VisitMut, visit_block_mut, visit_expr_mut};
use syn::{
    Block, Expr, ExprMacro, ExprMethodCall, GenericArgument, Ident, Signature, TypeParamBound,
    parse_quote, parse2,
};

use crate::exports::{ArgumentsWithContext, CanRaiseError, CanWrapError};
use crate::parse_internal;

/// TODO: doc
pub fn desugar_error_handlers(
    signature: &Signature,
    body: &mut Block,
) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
    let self_mode = SelfMode::from_signature(signature);

    let mut visitor = ErrorHandlingVisitor {
        self_mode,
        bounds: HashSet::default(),
        error: None,
    };

    visit_block_mut(&mut visitor, body);

    if let Some(e) = visitor.error {
        Err(e)
    } else {
        Ok(Punctuated::from_iter(visitor.bounds))
    }
}

/// TODO: doc
pub struct ErrorHandlingVisitor {
    /// TODO: doc
    pub self_mode: SelfMode,
    /// TODO: doc
    pub bounds: HashSet<TypeParamBound>,
    /// TODO: doc
    pub error: Option<syn::Error>,
}

/// TODO: doc
pub enum SelfMode {
    /// TODO: doc
    Own,
    /// TODO: doc
    Borrow,
    /// TODO: doc
    Other,
}

impl<'a> VisitMut for ErrorHandlingVisitor {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        let replaced_res = self.replace_expr(expr);

        match replaced_res {
            Ok(None) => visit_expr_mut(self, expr),
            Ok(Some(replaced_expr)) => {
                *expr = replaced_expr;
                visit_expr_mut(self, expr)
            }
            Err(e) => self.error = Some(e),
        }
    }
}

impl ErrorHandlingVisitor {
    fn replace_expr(&mut self, expr: &Expr) -> syn::Result<Option<Expr>> {
        match expr {
            Expr::MethodCall(expr_method) => self.replace_error_method_expr(expr_method),
            Expr::Macro(expr_macro) => self.replace_raise_error_macro(expr_macro),
            _ => Ok(None),
        }
    }

    fn replace_error_method_expr(
        &mut self,
        expr_method: &ExprMethodCall,
    ) -> syn::Result<Option<Expr>> {
        let method_ident = &expr_method.method;

        if method_ident == "raise_error" {
            let replaced = self.replace_raise_error_method(expr_method)?;
            Ok(Some(replaced))
        } else if method_ident == "wrap_error" {
            let replaced = self.replace_wrap_error_method(expr_method)?;
            Ok(Some(replaced))
        } else if method_ident == "raise_and_wrap_error" {
            let replaced = self.replace_raise_and_wrap_error_method(expr_method)?;
            Ok(Some(replaced))
        } else {
            Ok(None)
        }
    }

    fn replace_raise_error_macro(&mut self, expr_macro: &ExprMacro) -> syn::Result<Option<Expr>> {
        let Ok(macro_ident) = parse2::<Ident>(expr_macro.mac.path.to_token_stream()) else {
            return Ok(None);
        };

        if macro_ident != "raise_error" {
            return Ok(None);
        }

        let args = self.self_mode.to_args(&expr_macro.mac.tokens)?;

        let replaced_expr = parse_internal! {
            Self::raise_error(#args)
        };

        self.bounds
            .insert(self.self_mode.to_raise_arguments_bound()?);

        Ok(Some(replaced_expr))
    }

    fn replace_raise_error_method(&mut self, expr_method: &ExprMethodCall) -> syn::Result<Expr> {
        if !expr_method.args.is_empty() {
            return Err(syn::Error::new(
                expr_method.span(),
                "`.raise_error()` must be called with no argument",
            ));
        }

        if let Some(generics) = &expr_method.turbofish {
            let mut args = generics.args.iter();

            if let Some(arg) = args.next() {
                let GenericArgument::Type(arg_type) = arg else {
                    return Err(syn::Error::new(
                        arg.span(),
                        "turbofish in `.raise_error::<T>()` must contain one type argument",
                    ));
                };

                self.bounds.insert(parse_internal! {
                    #CanRaiseError<#arg_type>
                });
            }

            if let Some(arg) = args.next() {
                return Err(syn::Error::new(
                    arg.span(),
                    "turbofish in `.raise_error::<T>()` must contain only one type argument",
                ));
            }
        }

        let receiver = expr_method.receiver.as_ref();

        let replaced_expr = parse_internal! {
            #receiver.map_err(Self::raise_error)
        };

        Ok(Expr::MethodCall(replaced_expr))
    }

    fn replace_wrap_error_method(&mut self, expr_method: &ExprMethodCall) -> syn::Result<Expr> {
        if expr_method.turbofish.is_some() {
            return Err(syn::Error::new(
                expr_method.turbofish.span(),
                "turbofish is not allowed in `.wrap_error()`",
            ));
        }

        let receiver = expr_method.receiver.as_ref();
        let args = self.self_mode.to_args(&expr_method.args)?;

        let replaced_expr = parse_internal! {
            #receiver.map_err(|__error__| {
                Self::wrap_error(
                    __error__,
                    #args,
                )
            })
        };

        self.bounds
            .insert(self.self_mode.to_wrap_arguments_bound()?);

        Ok(Expr::MethodCall(replaced_expr))
    }

    fn replace_raise_and_wrap_error_method(
        &mut self,
        expr_method: &ExprMethodCall,
    ) -> syn::Result<Expr> {
        if let Some(generics) = &expr_method.turbofish {
            let mut args = generics.args.iter();

            if let Some(arg) = args.next() {
                let GenericArgument::Type(arg_type) = arg else {
                    return Err(syn::Error::new(
                        arg.span(),
                        "turbofish in `.raise_and_wrap_error::<T>()` must contain one type argument",
                    ));
                };

                self.bounds.insert(parse_internal! {
                    #CanRaiseError<#arg_type>
                });
            }

            if let Some(arg) = args.next() {
                return Err(syn::Error::new(
                    arg.span(),
                    "turbofish in `.raise_and_wrap_error::<T>()` must contain only one type argument",
                ));
            }
        }

        let args = self.self_mode.to_args(&expr_method.args)?;

        let receiver = expr_method.receiver.as_ref();

        let replaced_expr = parse_internal! {
            #receiver.map_err(|__error__| {
                Self::wrap_error(
                    Self::raise_error(__error__),
                    #args,
                )
            })
        };

        self.bounds
            .insert(self.self_mode.to_wrap_arguments_bound()?);

        Ok(Expr::MethodCall(replaced_expr))
    }
}

impl SelfMode {
    /// TODO: docs
    pub fn from_signature(signature: &Signature) -> Self {
        let Some(self_arg) = signature.inputs.first() else {
            return Self::Other;
        };

        if self_arg == &parse_quote!(&self) || self_arg == &parse_quote!(&mut self) {
            Self::Borrow
        } else if self_arg == &parse_quote!(self) {
            Self::Own
        } else {
            Self::Other
        }
    }

    /// TODO: docs
    pub fn to_args<Args: ToTokens>(&self, args: Args) -> syn::Result<Expr> {
        let expr = match self {
            Self::Borrow => {
                parse_internal! {
                    #ArgumentsWithContext::new(
                        self,
                        ::core::format_args!(#args),
                    )
                }
            }
            Self::Own => {
                parse_internal! {
                    #ArgumentsWithContext::new(
                        &self,
                        ::core::format_args!(#args),
                    )
                }
            }
            Self::Other => {
                parse_internal! {
                    ::core::format_args!(#args)
                }
            }
        };

        Ok(expr)
    }

    /// TODO: docs
    pub fn to_raise_arguments_bound(&self) -> syn::Result<TypeParamBound> {
        let expr = match self {
            Self::Borrow | Self::Own => {
                parse_internal! {
                    for<'a> #CanRaiseError<#ArgumentsWithContext<'a, Self>>
                }
            }
            Self::Other => {
                parse_internal! {
                    for<'a> CanRaiseError<::core::fmt::Arguments<'a>>
                }
            }
        };

        Ok(expr)
    }

    /// TODO: docs
    pub fn to_wrap_arguments_bound(&self) -> syn::Result<TypeParamBound> {
        let expr = match self {
            Self::Borrow | Self::Own => {
                parse_internal! {
                    for<'a> #CanWrapError<#ArgumentsWithContext<'a, Self>>
                }
            }
            Self::Other => {
                parse_internal! {
                    for<'a> CanWrapError<::core::fmt::Arguments<'a>>
                }
            }
        };

        Ok(expr)
    }
}
