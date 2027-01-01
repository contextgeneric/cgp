use proc_macro2::Span;
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::token::Semi;
use syn::{Attribute, Error, Token, Type, WherePredicate, parse2};

use crate::exports::{TypeKey, UseType};
use crate::functions::{override_synthesized_span, place_after, place_before};
use crate::parse_internal;
use crate::types::delegate_component::{
    DelegateKey, EvalDelegateEntries, EvalDelegateKey, EvaluatedDelegateEntry, EvaluatedDelegateKey,
};

/// A `type Key = Type;` statement, which binds the key of an abstract type to a type. It lowers to
/// the entry `Key: UseType<Type>`, with a guard that `Key` is the key of an abstract type.
#[derive(Debug, Clone)]
pub struct TypeDelegateStatement {
    /// The `type` keyword.
    pub type_token: Token![type],
    /// The key, with the attributes that stand in front of `type`.
    pub key: DelegateKey,
    /// The `=`, where the generated tokens of the entry go.
    pub eq: Token![=],
    /// The type.
    pub ty: Type,
    /// The statement's semicolon.
    pub semi: Semi,
}

impl Parse for TypeDelegateStatement {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;
        let type_token = input.parse()?;
        let mut key: DelegateKey = input.parse()?;
        key.attributes_mut().splice(0..0, attributes);

        Ok(Self {
            type_token,
            key,
            eq: input.parse()?,
            ty: input.parse()?,
            semi: input.parse()?,
        })
    }
}

impl EvalDelegateEntries for TypeDelegateStatement {
    fn eval_entries(&self, table_type: &Type) -> syn::Result<Vec<EvaluatedDelegateEntry>> {
        let ty = &self.ty;
        let eq_span = self.eq.span();
        let value: Type = override_synthesized_span(eq_span, &parse_internal!( #UseType< #ty > ))?;

        self.key
            .eval()?
            .into_iter()
            .map(|key| {
                let guard = type_component_bound(&key, eq_span)?;

                Ok(EvaluatedDelegateEntry {
                    table_type: table_type.clone(),
                    generics: key.generics,
                    key: key.key,
                    value: value.clone(),
                    span: key.span,
                    delegate_span: Some(eq_span),
                    params_span: None,
                    guard: Some(guard),
                })
            })
            .collect()
    }
}

/// The bound `TypeKey<Component>: Sized`, which holds only when the component of `key` is the key
/// of an abstract type. The doc of `TypeKey` in `cgp-component` gives the reason for this form.
///
/// The compiler reports a wrong key at the path of the bound, `::core::marker::Sized`. The path
/// begins at the empty place [before](place_before) the component and ends at the one
/// [after](place_after) it, so the error marks the component alone. Without these places, the
/// generated tokens stand at `fallback`.
///
/// Postcondition: the user's tokens keep their spans.
///
/// Errors: a path without a type, which names no component to bound.
fn type_component_bound(key: &EvaluatedDelegateKey, fallback: Span) -> syn::Result<WherePredicate> {
    let component = key.component.as_ref().ok_or_else(|| {
        Error::new(
            key.span,
            "this path names no component; a `type` statement binds the key of an abstract type",
        )
    })?;

    let before = place_before(component, fallback);
    let after = place_after(component, fallback);

    let opening = override_synthesized_span(before, &quote!(#TypeKey <))?;
    let closing = override_synthesized_span(after, &quote!(>:))?;
    let path_start = quote_spanned!(before=> ::);
    let path_end = quote_spanned!(after=> core::marker::Sized);

    parse2(quote!(#opening #component #closing #path_start #path_end))
}
