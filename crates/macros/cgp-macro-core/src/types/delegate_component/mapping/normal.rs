use syn::Type;
use syn::parse::{Parse, ParseStream};
use syn::token::Colon;

use crate::types::delegate_component::{
    DelegateKey, DelegateValue, EvalDelegateEntries, EvalDelegateKey, EvalDelegateValue,
    EvaluatedDelegateEntry, ExtractInnerDelegateTables, InnerDelegateTable,
};

/// A `Key: Value` mapping — the common form, whose evaluated `Delegate` is the
/// value type directly.
#[derive(Debug, Clone)]
pub struct NormalDelegateMapping {
    /// The key.
    pub key: DelegateKey,
    /// The colon.
    pub colon: Colon,
    /// The provider value.
    pub value: DelegateValue,
}

impl Parse for NormalDelegateMapping {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let key = input.parse()?;
        let colon = input.parse()?;
        let value = input.parse()?;

        Ok(Self { key, colon, value })
    }
}

impl EvalDelegateEntries for NormalDelegateMapping {
    fn eval_entries(&self, table_type: &Type) -> syn::Result<Vec<EvaluatedDelegateEntry>> {
        let keys = self.key.eval()?;
        let value_type = self.value.eval()?;

        let mut entries = Vec::new();

        for key in keys {
            entries.push(EvaluatedDelegateEntry {
                table_type: table_type.clone(),
                generics: key.generics,
                key: key.key,
                value: value_type.clone(),
                span: key.span,
                delegate_span: None,
                params_span: None,
                guard: None,
            })
        }

        Ok(entries)
    }
}

impl ExtractInnerDelegateTables for NormalDelegateMapping {
    fn extract_inner_tables(&self) -> Vec<InnerDelegateTable> {
        self.value.extract_inner_tables()
    }
}
