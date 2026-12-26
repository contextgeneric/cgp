use syn::{Stmt, Type};

use crate::parse_internal;
use crate::types::implicits::{ContextRead, FieldRead, ImplicitBound, ImplicitSource};

/// One `#[implicit]` argument parsed into the field it reads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImplicitArgField {
    /// What the field is read from.
    pub source: ImplicitSource,
    /// The field, and how it is read.
    pub field: FieldRead,
    /// The argument's type.
    pub arg_type: Type,
}

impl ImplicitArgField {
    /// The argument's bound, on the type that its source reads from.
    pub fn bound(&self) -> syn::Result<ImplicitBound> {
        Ok(ImplicitBound {
            owner: self.source.owner()?,
            field: self.field.clone(),
        })
    }

    /// How the argument uses the context.
    pub fn context_read(&self) -> ContextRead {
        match (&self.source, self.field.field_mut) {
            (ImplicitSource::Argument { .. }, _) => ContextRead::None,
            (ImplicitSource::Context, None) => ContextRead::Shared,
            (ImplicitSource::Context, Some(_)) => ContextRead::Mutable,
        }
    }

    /// Builds the statement that reads the field into the argument.
    pub fn to_statement(&self) -> syn::Result<Stmt> {
        let field_name = &self.field.field_name;
        let arg_type = &self.arg_type;
        let read = self
            .field
            .to_read_expr(&self.source.owner()?, self.source.receiver()?);

        Ok(parse_internal! {
            let #field_name: #arg_type = #read;
        })
    }
}
