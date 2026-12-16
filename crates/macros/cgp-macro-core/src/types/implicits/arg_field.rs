use quote::quote;
use syn::token::Mut;
use syn::{Ident, Stmt, Type, WherePredicate, parse_quote};

use crate::exports::{FieldGetter, ValueGetter};
use crate::parse_internal;
use crate::types::field::{FieldName, HasFieldBound};
use crate::types::getter::{FieldMode, GetFieldExpr, GetFieldWithModeExpr};
use crate::types::implicits::ImplicitRead;

/// One `#[implicit]` argument parsed into the field it reads.
#[derive(Clone, Eq, PartialEq)]
pub struct ImplicitArgField {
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
    /// The argument's type.
    pub arg_type: Type,
}

impl ImplicitArgField {
    /// The argument's field tag type.
    fn tag_type(&self) -> Type {
        let field_name = FieldName::from(self.field_name.clone());
        parse_quote!(#field_name)
    }

    /// Builds the `HasField` bound a bare field read requires.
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

    /// Builds the predicate of a read through a getter; `None` for a bare reference.
    pub fn to_getter_predicate(&self) -> Option<WherePredicate> {
        match &self.read {
            ImplicitRead::Field => None,
            ImplicitRead::Value(getter) => {
                let tag = self.tag_type();
                let field_type = &self.field_type;

                Some(parse_quote!(#getter: #ValueGetter<Self, #tag, Value = #field_type>))
            }
            ImplicitRead::Borrow(getter) => {
                let tag = self.tag_type();
                let field_type = &self.field_type;

                Some(parse_quote!(#getter: #FieldGetter<Self, #tag, Value = #field_type>))
            }
        }
    }

    /// Builds the statement that reads the field into the argument.
    pub fn to_statement(&self) -> syn::Result<Stmt> {
        let field_name = &self.field_name;
        let arg_type = &self.arg_type;

        match &self.read {
            ImplicitRead::Field => {
                let get_field_expr = GetFieldWithModeExpr {
                    field_mode: self.field_mode.clone(),
                    get_field: GetFieldExpr {
                        receiver: parse_internal!(self),
                        field_mut: self.field_mut,
                        field_name: self.field_name.clone().into(),
                    },
                };

                let statement = parse_internal! {
                    let #field_name: #arg_type = #get_field_expr;
                };

                Ok(statement)
            }
            ImplicitRead::Value(getter) => {
                let tag = self.tag_type();
                let read = quote! {
                    <#getter as #ValueGetter<Self, #tag>>::get_value(
                        self,
                        ::core::marker::PhantomData,
                    )
                };

                let statement = parse_internal! {
                    let #field_name: #arg_type = #read;
                };

                Ok(statement)
            }
            ImplicitRead::Borrow(getter) => {
                let tag = self.tag_type();
                let read = quote! {
                    <#getter as #FieldGetter<Self, #tag>>::get_field(
                        self,
                        ::core::marker::PhantomData,
                    )
                };

                let statement = parse_internal! {
                    let #field_name: #arg_type = #read;
                };

                Ok(statement)
            }
        }
    }
}
