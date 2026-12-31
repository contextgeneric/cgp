use proc_macro2::Span;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::token::Semi;
use syn::{Attribute, Error, Token, Type, WherePredicate};

use crate::exports::{IsTypeComponent, UseType};
use crate::functions::{override_synthesized_span, place_after};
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

/// The bound that the component of `key` is the key of an abstract type, with the generated tokens
/// at the [place after](place_after) the component, or at `fallback`.
///
/// The compiler reports the unmet bound at the statement unless the component names a parameter of
/// the impl, as `Value<Tag>` does in `type <Tag> Value<Tag> = T;`. The impl then never applies, and
/// the mistake appears where the type is used.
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

    override_synthesized_span(
        place_after(component, fallback),
        &parse_internal!( #component: #IsTypeComponent ),
    )
}
