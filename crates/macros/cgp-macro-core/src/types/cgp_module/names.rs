use std::collections::BTreeMap;

use syn::{Generics, Ident, Type};

/// The name under which a module type's parameters record a mention of `Self`, which in a module
/// type's body stands for the context.
pub const CONTEXT_MENTION: &str = "Self";

/// The parameter a hidden item takes for the context, when its type mentions `Self`.
pub const HIDDEN_CONTEXT_PARAM: &str = "__Context__";

use crate::types::cgp_module::ModuleTypeItem;

/// What the rewrites need to know about each module type.
pub struct ModuleTypeNames {
    /// Each module type by name.
    pub types: BTreeMap<Ident, ModuleTypeName>,
    /// The module's `#[generics]` parameters, which every capturing type takes on its alias.
    pub module_generics: Vec<Ident>,
    /// The defaults of the `#[generics]` parameters that have one, which the aliases repeat.
    pub module_generic_defaults: BTreeMap<Ident, Type>,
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
    /// every type, as `infer_module_type_params` gives it, and the module's `#[generics]`
    /// parameters.
    pub fn new(
        types: &[ModuleTypeItem],
        params: &BTreeMap<Ident, Vec<Ident>>,
        module_generics: &[Ident],
    ) -> Self {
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

        Self {
            types,
            module_generics: module_generics.to_vec(),
            module_generic_defaults: BTreeMap::new(),
        }
    }

    /// These names with `defaults` as the `#[generics]` parameters' defaults.
    pub fn with_module_generic_defaults(self, defaults: BTreeMap<Ident, Type>) -> Self {
        Self {
            module_generic_defaults: defaults,
            ..self
        }
    }

    /// Whether `ident` captures, so its alias takes `Context` and its references take `Self`.
    /// Every capturing type does, whatever it mentions; a type whose fields leave the context
    /// unused carries a `PhantomData<Self>`, or its alias fails with `E0091`.
    pub fn uses_context(&self, ident: &Ident) -> bool {
        self.types[ident].has_params()
    }

    /// Whether `ident` reaches `Self`, so its hidden item takes [`HIDDEN_CONTEXT_PARAM`].
    pub fn captures_self(&self, ident: &Ident) -> bool {
        self.types[ident]
            .params
            .iter()
            .any(|param| param == CONTEXT_MENTION)
    }

    /// The module generics among `ident`'s parameters, in order, which its alias takes after
    /// `Context`, so a reference over `Self` names them after `Self`, as `Amount<Self, T>`. A
    /// capturing type's parameters hold every module generic.
    pub fn module_generics_of(&self, ident: &Ident) -> Vec<Ident> {
        self.types[ident]
            .params
            .iter()
            .filter(|param| self.module_generics.contains(param))
            .cloned()
            .collect()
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
