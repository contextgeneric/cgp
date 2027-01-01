use proc_macro2::TokenStream;
use quote::quote;
use syn::token::Mut;
use syn::{Expr, Ident, Type, WherePredicate, parse_quote};

use crate::exports::{FieldGetter, ValueGetter};
use crate::types::field::{FieldName, HasFieldBound};
use crate::types::getter::{FieldMode, GetFieldExpr, GetFieldWithModeExpr};
use crate::types::implicits::ImplicitRead;

/// The field that an implicit argument reads and how it reads it, whatever type has the field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldRead {
    /// The field's name.
    pub field_name: Ident,
    /// The field's type.
    pub field_type: Type,
    /// The `mut` of a `&mut` argument.
    pub field_mut: Option<Mut>,
    /// How the field is read.
    pub field_mode: FieldMode,
    /// How the argument is read, which its predicate and binding follow.
    pub read: ImplicitRead,
}

impl FieldRead {
    /// The field's tag type.
    fn tag_type(&self) -> Type {
        let field_name = FieldName::from(self.field_name.clone());
        parse_quote!(#field_name)
    }

    /// Builds the `HasField` bound of a bare reference read; `None` for a read through a getter.
    pub fn to_has_field_bound(&self) -> Option<HasFieldBound> {
        match &self.read {
            ImplicitRead::Field => Some(HasFieldBound {
                field_type: self.field_type.clone(),
                field_mut: self.field_mut,
                field_mode: self.field_mode.clone(),
                tag_type: self.tag_type(),
            }),
            ImplicitRead::Value(_) | ImplicitRead::Borrow(_) => None,
        }
    }

    /// Builds the predicate of a read of `owner`'s field through a getter; `None` for a bare
    /// reference.
    pub fn to_getter_predicate(&self, owner: &Type) -> Option<WherePredicate> {
        let tag = self.tag_type();
        let field_type = &self.field_type;

        match &self.read {
            ImplicitRead::Field => None,
            ImplicitRead::Value(getter) => {
                Some(parse_quote!(#getter: #ValueGetter<#owner, #tag, Value = #field_type>))
            }
            ImplicitRead::Borrow(getter) => {
                Some(parse_quote!(#getter: #FieldGetter<#owner, #tag, Value = #field_type>))
            }
        }
    }

    /// Builds the expression that reads the field of `owner` from `receiver`.
    pub fn to_read_expr(&self, owner: &Type, receiver: Expr) -> TokenStream {
        match &self.read {
            ImplicitRead::Field => {
                let get_field_expr = GetFieldWithModeExpr {
                    field_mode: self.field_mode.clone(),
                    get_field: GetFieldExpr {
                        receiver,
                        field_mut: self.field_mut,
                        field_name: self.field_name.clone().into(),
                    },
                };
                quote!(#get_field_expr)
            }
            ImplicitRead::Value(getter) => {
                let tag = self.tag_type();
                quote! {
                    <#getter as #ValueGetter<#owner, #tag>>::get_value(
                        #receiver,
                        ::core::marker::PhantomData,
                    )
                }
            }
            ImplicitRead::Borrow(getter) => {
                let tag = self.tag_type();
                quote! {
                    <#getter as #FieldGetter<#owner, #tag>>::get_field(
                        #receiver,
                        ::core::marker::PhantomData,
                    )
                }
            }
        }
    }
}
