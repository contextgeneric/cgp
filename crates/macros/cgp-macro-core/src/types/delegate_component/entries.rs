use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Generics, ItemImpl, Type};

use crate::types::delegate_component::{
    DelegateMapping, DelegateStatement, EvalDelegateEntries, ExtractInnerDelegateTables,
    InnerDelegateTable,
};

/// A table body: leading statements (`open`/`namespace`/`for`/`type`) followed by the
/// comma-separated mappings. Statements must lead, which is why one written
/// after a mapping fails to parse. The `Default` value is the empty table, which
/// is what a `cgp_namespace!` header written without a body parses to.
#[derive(Debug, Clone, Default)]
pub struct DelegateEntries {
    /// The leading statements.
    pub statements: Vec<DelegateStatement>,
    /// The mappings.
    pub entries: Punctuated<DelegateMapping, Comma>,
}

impl Parse for DelegateEntries {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut statements = Vec::new();

        while DelegateStatement::peek_statement(input) {
            let statement = input.parse()?;
            statements.push(statement);
        }

        let entries = Punctuated::parse_terminated(input)?;

        Ok(Self {
            statements,
            entries,
        })
    }
}

impl EvalDelegateEntries for DelegateEntries {
    fn eval_entries(
        &self,
        table_type: &Type,
    ) -> syn::Result<Vec<crate::types::delegate_component::EvaluatedDelegateEntry>> {
        let mut evaluated_entries = Vec::new();

        for statement in &self.statements {
            evaluated_entries.extend(statement.eval_entries(table_type)?);
        }

        for entry in &self.entries {
            evaluated_entries.extend(entry.eval_entries(table_type)?);
        }

        Ok(evaluated_entries)
    }
}

impl DelegateEntries {
    /// Lower every statement and mapping to evaluated entries and render each
    /// into its `DelegateComponent`/`IsProviderFor` impl pair.
    pub fn build_impls(
        &self,
        table_type: &Type,
        outer_generics: &Generics,
    ) -> syn::Result<Vec<ItemImpl>> {
        let mut item_impls = Vec::new();

        let evaluated_entries = self.eval_entries(table_type)?;

        for evaluated_entry in evaluated_entries {
            let delegate_component_impl =
                evaluated_entry.build_delegate_component_impl(outer_generics)?;

            let is_provider_impl = evaluated_entry.build_is_provider_for_impl(outer_generics)?;

            item_impls.push(delegate_component_impl);
            item_impls.push(is_provider_impl);
        }

        Ok(item_impls)
    }
}

impl ExtractInnerDelegateTables for DelegateEntries {
    fn extract_inner_tables(&self) -> Vec<InnerDelegateTable> {
        // Statements are walked as well as mappings, because a `for` loop's body
        // holds mappings whose values may open a nested table.
        self.statements
            .iter()
            .flat_map(|statement| statement.extract_inner_tables())
            .chain(
                self.entries
                    .iter()
                    .flat_map(|entry| entry.extract_inner_tables()),
            )
            .collect()
    }
}
