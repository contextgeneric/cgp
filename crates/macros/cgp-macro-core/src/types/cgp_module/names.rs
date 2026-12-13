use std::collections::BTreeMap;

use syn::{Generics, Ident, Type};

use crate::types::cgp_module::ModuleTypeItem;

/// What the rewrites need to know about each module type.
pub struct ModuleTypeNames {
    /// Each module type by name.
    pub types: BTreeMap<Ident, ModuleTypeName>,
}

/// One module type, as the rewrites see it.
pub struct ModuleTypeName {
    /// Whether the type is `pub`, which makes it an associated type of the module trait.
    pub public: bool,
    /// The parameters `infer_module_type_params` gave it.
    pub params: Vec<Ident>,
    /// Whether it is a struct or an enum, or an alias with its body.
    pub kind: ModuleTypeKind,
}

/// The kind of a module type.
pub enum ModuleTypeKind {
    /// A struct or an enum, which a type with parameters emits as a hidden item.
    Item,
    /// A type alias, with its own generics and its body as the user wrote them.
    Alias {
        /// The alias's own generics.
        generics: Box<Generics>,
        /// The alias's body.
        body: Box<Type>,
    },
}

impl ModuleTypeNames {
    /// The names of `types`, with each type's parameters from `params`, which holds an entry for
    /// every type, as `infer_module_type_params` gives it.
    pub fn new(types: &[ModuleTypeItem], params: &BTreeMap<Ident, Vec<Ident>>) -> Self {
        let types = types
            .iter()
            .map(|item| {
                let kind = match item {
                    ModuleTypeItem::Alias(alias) => ModuleTypeKind::Alias {
                        generics: Box::new(alias.generics.clone()),
                        body: alias.ty.clone(),
                    },
                    _ => ModuleTypeKind::Item,
                };
                let name = ModuleTypeName {
                    public: item.is_public(),
                    params: params.get(item.ident()).cloned().unwrap_or_default(),
                    kind,
                };
                (item.ident().clone(), name)
            })
            .collect();

        Self { types }
    }

    /// The module type named `ident`, if there is one.
    pub fn get(&self, ident: &Ident) -> Option<&ModuleTypeName> {
        self.types.get(ident)
    }

    /// The hidden item's name for `ident`, as `__Amount`, with `ident`'s span.
    pub fn hidden_ident(ident: &Ident) -> Ident {
        Ident::new(&format!("__{ident}"), ident.span())
    }
}

impl ModuleTypeName {
    /// Whether the type mentions an abstract type or a module generic.
    pub fn has_params(&self) -> bool {
        !self.params.is_empty()
    }

    /// Whether the type is emitted as a hidden item: a struct or an enum with parameters.
    pub fn has_hidden_item(&self) -> bool {
        self.has_params() && matches!(self.kind, ModuleTypeKind::Item)
    }
}
