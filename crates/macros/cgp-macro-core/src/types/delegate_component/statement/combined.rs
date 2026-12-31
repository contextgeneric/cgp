use syn::parse::{Parse, ParseStream};
use syn::token::For;
use syn::{Attribute, Error, Token, Type};

use crate::traits::PeekKeyword;
use crate::types::delegate_component::{
    EvalDelegateEntries, EvaluatedDelegateEntry, ExtractInnerDelegateTables, ForDelegateStatement,
    InnerDelegateTable, NamespaceDelegateStatement, OpenDelegateStatement, TypeDelegateStatement,
};
use crate::types::keywords::{Namespace, Open};

/// A leading table statement — `namespace`, `open`, `for`, or `type` — all of which
/// lower into the same flat entry list as ordinary mappings.
#[derive(Debug, Clone)]
pub enum DelegateStatement {
    /// A `namespace` statement.
    Namespace(NamespaceDelegateStatement),
    /// An `open` statement.
    Open(OpenDelegateStatement),
    /// A `for` statement.
    For(Box<ForDelegateStatement>),
    /// A `type` statement.
    Type(Box<TypeDelegateStatement>),
}

impl DelegateStatement {
    /// Returns whether the input begins with a statement keyword, so all leading
    /// statements are consumed before the mappings.
    pub fn peek_statement(input: ParseStream) -> bool {
        input.peek_keyword::<Namespace>()
            || input.peek_keyword::<Open>()
            || input.peek(For)
            || Self::peek_type(input)
    }

    /// Returns whether the input begins with a `type` statement, which alone may have attributes
    /// in front of its keyword.
    fn peek_type(input: ParseStream) -> bool {
        let fork = input.fork();

        fork.call(Attribute::parse_outer).is_ok() && fork.peek(Token![type])
    }
}

impl Parse for DelegateStatement {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek_keyword::<Namespace>() {
            let namespace_entry = input.parse()?;
            Ok(Self::Namespace(namespace_entry))
        } else if input.peek_keyword::<Open>() {
            let open_entry = input.parse()?;
            Ok(Self::Open(open_entry))
        } else if input.peek(For) {
            let for_entry = input.parse()?;
            Ok(Self::For(for_entry))
        } else if Self::peek_type(input) {
            let type_entry = input.parse()?;
            Ok(Self::Type(type_entry))
        } else {
            Err(Error::new(input.span(), "invalid delegate statement"))
        }
    }
}

impl EvalDelegateEntries for DelegateStatement {
    fn eval_entries(&self, table_type: &Type) -> syn::Result<Vec<EvaluatedDelegateEntry>> {
        match self {
            Self::Namespace(entry) => entry.eval_entries(table_type),
            Self::Open(entry) => entry.eval_entries(table_type),
            Self::For(entry) => entry.eval_entries(table_type),
            Self::Type(entry) => entry.eval_entries(table_type),
        }
    }
}

impl ExtractInnerDelegateTables for DelegateStatement {
    fn extract_inner_tables(&self) -> Vec<InnerDelegateTable> {
        match self {
            // `namespace` and `open` carry no values, and the value of `type` is a plain type, so
            // none of them can open a table.
            Self::Namespace(_) | Self::Open(_) | Self::Type(_) => Vec::new(),
            Self::For(statement) => statement.extract_inner_tables(),
        }
    }
}
