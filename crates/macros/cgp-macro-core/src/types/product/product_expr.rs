use syn::Expr;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;

use crate::functions::parse_internal;
use crate::types::shape::cons_expr;

/// The value-level `product!` macro: a list of expression items that folds into a
/// `Cons(..)`/`Nil` value expression. The type-level counterpart is `ProductType`.
pub struct ProductExpr {
    /// The entries.
    pub exprs: Punctuated<Expr, Comma>,
}

impl ProductExpr {
    /// Fold the items right-to-left onto `Nil` with the `Cons` tuple-struct
    /// constructor, yielding a value expression (not a type).
    /// Expands the list into nested `Cons` values.
    pub fn eval(&self) -> syn::Result<Expr> {
        parse_internal(cons_expr(&self.exprs))
    }
}

impl Parse for ProductExpr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let exprs = Punctuated::parse_terminated(input)?;

        Ok(Self { exprs })
    }
}
