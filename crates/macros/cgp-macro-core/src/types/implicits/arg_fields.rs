use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{Block, Generics, ImplItem, Type, TypeParamBound};

use crate::functions::extract_and_parse_implicit_args;
use crate::parse_internal;
use crate::traits::{AddTypeParamBounds, ToTypeParamBounds};
use crate::types::implicits::ImplicitArgField;

/// The `#[implicit]` arguments of a function or impl block.
#[derive(Default, Clone)]
pub struct ImplicitArgFields {
    /// The arguments.
    pub fields: Vec<ImplicitArgField>,
}

impl ImplicitArgFields {
    /// Creates the list from its fields.
    pub fn new(fields: Vec<ImplicitArgField>) -> Self {
        Self { fields }
    }
}

impl ToTypeParamBounds for ImplicitArgFields {
    fn to_type_param_bounds(&self) -> syn::Result<Punctuated<TypeParamBound, Plus>> {
        let mut constraints: Punctuated<TypeParamBound, Plus> = Punctuated::new();

        for field in &self.fields {
            if let Some(constraint) = field.to_has_field_bound() {
                constraints.push(parse_internal!(#constraint));
            }
        }

        Ok(constraints)
    }
}

impl ImplicitArgFields {
    /// Adds the arguments' predicates to a `where` clause: the joined `Self:` bounds of the
    /// `Field` reads, then one predicate per distinct getter read.
    pub fn add_bounds(&self, self_type: &Type, generics: &mut Generics) -> syn::Result<()> {
        self.add_type_param_bounds(self_type, generics)?;

        let mut predicates: Vec<syn::WherePredicate> = Vec::new();
        for predicate in self
            .fields
            .iter()
            .filter_map(ImplicitArgField::to_getter_predicate)
        {
            if !predicates.contains(&predicate) {
                predicates.push(predicate);
            }
        }

        if !predicates.is_empty() {
            generics.make_where_clause().predicates.extend(predicates);
        }

        Ok(())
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

    /// Extracts the implicit arguments from an impl block's methods.
    pub fn extract_from_impl_items(impl_items: &mut [ImplItem]) -> syn::Result<Self> {
        let mut all_fields = Vec::new();

        for item in impl_items {
            if let ImplItem::Fn(method) = item {
                let implicit_args = extract_and_parse_implicit_args(&mut method.sig.inputs)?;
                implicit_args.prepend_to_block(&mut method.block)?;

                for implicit_arg in implicit_args.fields {
                    if !all_fields.contains(&implicit_arg) {
                        all_fields.push(implicit_arg);
                    }
                }
            }
        }

        Ok(ImplicitArgFields { fields: all_fields })
    }
}
