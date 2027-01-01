use syn::{Block, ImplItem};

use crate::functions::extract_and_parse_implicit_args;
use crate::types::implicits::{ImplicitArgField, ImplicitBound};

/// The `#[implicit]` arguments of a function.
#[derive(Default, Clone)]
pub struct ImplicitArgFields {
    /// The arguments, in order.
    pub fields: Vec<ImplicitArgField>,
}

impl ImplicitArgFields {
    /// Creates the list from its fields.
    pub fn new(fields: Vec<ImplicitArgField>) -> Self {
        Self { fields }
    }

    /// The arguments' bounds, one for each argument, in order.
    pub fn bounds(&self) -> syn::Result<Vec<ImplicitBound>> {
        self.fields.iter().map(ImplicitArgField::bound).collect()
    }

    /// Prepends the field reads to a block.
    pub fn prepend_to_block(&self, block: &mut Block) -> syn::Result<()> {
        let block_statements = core::mem::take(&mut block.stmts);

        for field in &self.fields {
            let statement = field.to_statement()?;
            block.stmts.push(statement);
        }

        block.stmts.extend(block_statements);

        Ok(())
    }
}

/// Moves the implicit arguments of an impl block's methods into the methods' bodies, and returns
/// the bounds that the arguments need.
pub fn lower_implicit_args_in_impl_items(
    impl_items: &mut [ImplItem],
) -> syn::Result<Vec<ImplicitBound>> {
    let mut bounds = Vec::new();

    for item in impl_items {
        if let ImplItem::Fn(method) = item {
            let implicit_args = extract_and_parse_implicit_args(&mut method.sig.inputs)?;
            implicit_args.prepend_to_block(&mut method.block)?;
            bounds.extend(implicit_args.bounds()?);
        }
    }

    Ok(bounds)
}
