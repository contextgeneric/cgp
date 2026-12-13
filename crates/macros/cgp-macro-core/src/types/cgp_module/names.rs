use std::collections::BTreeMap;

use syn::{GenericArgument, GenericParam, Generics, Ident, Lifetime, Type, parse_quote};

use crate::types::cgp_module::ModuleTypeItem;

/// The name under which a module type's parameters record a mention of `Self`, which in a module
/// type's body stands for the context.
pub const CONTEXT_MENTION: &str = "Self";

/// The parameter a hidden item takes for the context, when its type mentions `Self`.
pub const HIDDEN_CONTEXT_PARAM: &str = "__Context__";

/// What the rewrites need to know about each module type.
pub struct ModuleTypeNames {
    /// Each module type by name.
    pub types: BTreeMap<Ident, ModuleTypeName>,
    /// The module's `#[generics]` parameters, in their order, without their bounds and with their
    /// defaults, which every capturing type takes: the lifetimes first in each declaration, then
    /// the type and const parameters after the context.
    pub module_generics: Vec<GenericParam>,
}

/// One module type, as the rewrites see it.
pub struct ModuleTypeName {
    /// Whether the type is `pub`, which makes it an associated type of the module trait.
    pub public: bool,
    /// The parameters `infer_module_type_params` gave it.
    pub params: Vec<Ident>,
    /// The module's lifetimes, which every module type of a module with them takes before its own.
    pub lifetimes: Vec<Lifetime>,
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
    /// parameters, whose bounds it drops.
    ///
    /// Postcondition: every type's `lifetimes` are the `#[generics]` lifetimes, in their order,
    /// whatever the type mentions, so a module with a lifetime makes every type capture; and
    /// `module_generics` holds every `#[generics]` parameter, in its order, without its bounds.
    pub fn new(
        types: &[ModuleTypeItem],
        params: &BTreeMap<Ident, Vec<Ident>>,
        module_generics: &[GenericParam],
    ) -> Self {
        let module_generics: Vec<GenericParam> =
            module_generics.iter().map(without_bounds).collect();
        let lifetimes: Vec<Lifetime> = module_generics
            .iter()
            .filter_map(|param| match param {
                GenericParam::Lifetime(param) => Some(param.lifetime.clone()),
                _ => None,
            })
            .collect();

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
                    lifetimes: lifetimes.clone(),
                    kind,
                };
                (item.ident().clone(), name)
            })
            .collect();

        Self {
            types,
            module_generics,
        }
    }

    /// The type and const module generics among `ident`'s parameters, in order, which its alias
    /// takes after `Context`, so a reference over `Self` names them after `Self`, as
    /// `Amount<Self, T, N>`. A capturing type's parameters hold every one of them.
    pub fn module_generics_of(&self, ident: &Ident) -> Vec<Ident> {
        self.types[ident]
            .params
            .iter()
            .filter(|param| self.module_generic(param).is_some())
            .cloned()
            .collect()
    }

    /// The type or const module generic named `ident`, as `#[generics]` declares it, without its
    /// bounds and with its default.
    pub fn module_generic(&self, ident: &Ident) -> Option<&GenericParam> {
        self.module_generics.iter().find(|param| match param {
            GenericParam::Type(param) => param.ident == *ident,
            GenericParam::Const(param) => param.ident == *ident,
            GenericParam::Lifetime(_) => false,
        })
    }

    /// The declaration of the parameter `ident` of a hidden item or an alias: a const module
    /// generic as `const N: usize`, any other as a type parameter, and `Self` as `context`. Neither
    /// keeps a default.
    pub fn declared_param(&self, ident: &Ident, context: &Ident) -> GenericParam {
        if ident == CONTEXT_MENTION {
            return parse_quote!(#context);
        }
        match self.module_generic(ident) {
            Some(GenericParam::Const(param)) => GenericParam::Const(syn::ConstParam {
                default: None,
                eq_token: None,
                ..param.clone()
            }),
            _ => parse_quote!(#ident),
        }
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
    /// Whether the type takes parameters: an abstract type, `Self`, or a module generic, a module
    /// lifetime included.
    pub fn has_params(&self) -> bool {
        !self.params.is_empty() || !self.lifetimes.is_empty()
    }

    /// The module's lifetimes as the arguments of a reference to this type.
    pub fn lifetime_args(&self) -> impl Iterator<Item = GenericArgument> + '_ {
        self.lifetimes
            .iter()
            .map(|lifetime| GenericArgument::Lifetime(lifetime.clone()))
    }

    /// Whether the type is emitted as a hidden item: a struct or an enum with parameters.
    pub fn has_hidden_item(&self) -> bool {
        self.has_params() && matches!(self.kind, ModuleTypeKind::Item)
    }
}

/// A `#[generics]` parameter without its bounds, which the hidden items and the aliases declare
/// bare: a type parameter keeps its default, and a const parameter its type and default.
fn without_bounds(param: &GenericParam) -> GenericParam {
    match param {
        GenericParam::Type(param) => GenericParam::Type(syn::TypeParam {
            attrs: Vec::new(),
            colon_token: None,
            bounds: Default::default(),
            ..param.clone()
        }),
        GenericParam::Lifetime(param) => GenericParam::Lifetime(syn::LifetimeParam {
            attrs: Vec::new(),
            colon_token: None,
            bounds: Default::default(),
            ..param.clone()
        }),
        GenericParam::Const(param) => GenericParam::Const(syn::ConstParam {
            attrs: Vec::new(),
            ..param.clone()
        }),
    }
}
