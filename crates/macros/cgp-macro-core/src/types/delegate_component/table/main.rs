use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, GenericParam, ItemImpl, Type, braced};

use crate::functions::parse_internal;
use crate::traits::ParseOptionalKeyword;
use crate::types::delegate_component::{DelegateEntries, ExtractInnerDelegateTables};
use crate::types::empty_struct::EmptyStruct;
use crate::types::generics::ImplGenerics;
use crate::types::ident::IdentWithTypeGenerics;
use crate::types::keyword::Keyword;
use crate::types::keywords::New;

/// The whole parsed `delegate_components!` body: an optional generic list and
/// `new` keyword, the target type, and its braced table of entries.
pub struct DelegateTable {
    /// The table's outer attributes.
    pub attributes: Vec<Attribute>,
    /// The table's generic parameters.
    pub impl_generics: ImplGenerics,
    /// The `new` keyword, when the table declares its struct.
    pub new: Option<Keyword<New>>,
    /// The target type.
    pub table_type: Type,
    /// The table's entries.
    pub entries: DelegateEntries,
}

/// The lowered table: the generated impls and any structs (`new` target and
/// lifted inner tables). Its `ToTokens` emits the structs first, then the impls.
pub struct EvaluatedDelegateTable {
    /// The generated impls.
    pub item_impls: Vec<ItemImpl>,
    /// The generated structs.
    pub item_structs: Vec<EmptyStruct>,
}

impl Parse for DelegateTable {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attributes = input.call(Attribute::parse_outer)?;

        let impl_generics = input.parse()?;

        let new = input.parse_optional_keyword()?;

        let table_type = input.parse()?;

        let entries = {
            let body;
            braced!(body in input);

            body.parse()?
        };

        Ok(Self {
            attributes,
            impl_generics,
            new,
            table_type,
            entries,
        })
    }
}

impl DelegateTable {
    /// Whether `attribute` is a doc comment for the struct that `new` declares.
    pub fn documents_struct(&self, attribute: &Attribute) -> bool {
        self.new.is_some() && attribute.path().is_ident("doc")
    }

    /// Lower the table: emit the `new` struct if present, build every entry's
    /// impl pair, and lift out each nested `UseDelegate` inner table as its own
    /// struct and impls.
    pub fn eval(&self) -> syn::Result<EvaluatedDelegateTable> {
        let mut item_impls = Vec::new();
        let mut item_structs = Vec::new();

        if self.new.is_some() {
            let struct_type: IdentWithTypeGenerics =
                parse_internal(self.table_type.to_token_stream())?;

            // The target's type arguments name each parameter without its kind, so a
            // parameter the table's generic list declares `const` is restored as a
            // const parameter of the struct rather than read as a type parameter.
            let mut generics = struct_type.type_generics.to_generics();
            for param in generics.params.iter_mut() {
                if let GenericParam::Type(type_param) = param
                    && let Some(const_param) =
                        self.impl_generics
                            .generics
                            .params
                            .iter()
                            .find_map(|p| match p {
                                GenericParam::Const(c) if c.ident == type_param.ident => Some(c),
                                _ => None,
                            })
                {
                    let mut const_param = const_param.clone();
                    const_param.eq_token = None;
                    const_param.default = None;
                    *param = GenericParam::Const(const_param);
                }
            }

            let mut attributes = self.attributes.clone();
            attributes.retain(|attribute| self.documents_struct(attribute));
            let doc = attributes
                .is_empty()
                .then(|| format!("Wiring table `{}`.", struct_type.ident));
            item_structs.push(EmptyStruct {
                ident: struct_type.ident,
                generics,
                doc,
                attributes,
            });
        }

        item_impls.extend(
            self.entries
                .build_impls(&self.table_type, &self.impl_generics)?,
        );

        let inner_tables = self.entries.extract_inner_tables();

        for inner_table in inner_tables {
            item_structs.push(inner_table.build_table_struct());

            item_impls.extend(inner_table.build_impls()?);
        }

        Ok(EvaluatedDelegateTable {
            item_impls,
            item_structs,
        })
    }
}

impl ToTokens for EvaluatedDelegateTable {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        for item_struct in &self.item_structs {
            item_struct.to_tokens(tokens);
        }

        for item_impl in &self.item_impls {
            item_impl.to_tokens(tokens);
        }
    }
}
