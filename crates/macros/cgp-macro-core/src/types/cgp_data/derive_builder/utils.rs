use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, format_ident, quote};
use syn::token::Colon;
use syn::{AngleBracketedGenericArguments, FieldValue, Generics, Ident, Member, parse2};

use crate::functions::parse_internal;

/// Renders a generic list as angle-bracketed arguments.
pub fn to_generic_args(generics: &Generics) -> syn::Result<AngleBracketedGenericArguments> {
    if generics.params.is_empty() {
        parse2(quote! { < > })
    } else {
        parse2(generics.split_for_impl().1.to_token_stream())
    }
}

/// The generic identifier for a field's index.
pub fn index_to_generic_ident(index: usize) -> Ident {
    format_ident!("__F{}__", index)
}

/// Builds a field-value expression.
pub fn field_value_expr(field_member: Member, expr: TokenStream) -> syn::Result<FieldValue> {
    Ok(FieldValue {
        attrs: Vec::new(),
        member: field_member,
        colon_token: Some(Colon(Span::call_site())),
        expr: parse_internal(expr)?,
    })
}
