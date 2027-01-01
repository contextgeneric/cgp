use std::collections::BTreeMap;

use syn::{GenericArgument, GenericParam, Generics, Ident, Lifetime, Path, Type, parse_quote};

use crate::names::inner_module_ident;
use crate::types::cgp_module::ModuleTypeItem;

/// The name under which a module type's parameters record a mention of `Self`, which in a module
/// type's body stands for the context.
pub const CONTEXT_MENTION: &str = "Self";

/// The parameter an inner item takes for the context, when its type mentions `Self`.
pub const INNER_CONTEXT_PARAM: &str = "__Context__";

/// What the rewrites need to know about each module type.
pub struct ModuleTypeNames {
    /// The inner module's name, as `transfers_types`.
    pub inner_module: Ident,
    /// Each module type by name.
    pub types: BTreeMap<Ident, ModuleTypeName>,
}

/// One module type, as the rewrites see it.
pub struct ModuleTypeName {
    /// Whether the type is `pub`, which makes it an associated type of the module trait.
    pub public: bool,
    /// The parameters `infer_module_type_params` gave it.
    pub params: Vec<ModuleParam>,
    /// The module's lifetimes, which every module type of a module with them takes before its own.
    pub lifetimes: Vec<Lifetime>,
    /// Whether it is a struct or an enum, or an alias with its body.
    pub kind: ModuleTypeKind,
}

/// One parameter of a module type's inner item, beside the module's lifetimes.
pub enum ModuleParam {
    /// The context, which the type's body names as `Self`.
    Context,
    /// An abstract type, by the name that `#[use_type]` imports.
    AbstractType(Ident),
    /// A type or const parameter of the module's `#[generics]`.
    Generic {
        /// The parameter's name.
        ident: Ident,
        /// The parameter without its bounds and with its default.
        declaration: Box<GenericParam>,
    },
}

/// The kind of a module type.
pub enum ModuleTypeKind {
    /// A struct or an enum, which stands in the inner module when it has parameters.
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
    /// The names of `types` in the module `module`, with each type's parameters from `params`,
    /// which holds an entry for every type, as `infer_module_type_params` gives it, and the
    /// module's `#[generics]` parameters, whose bounds it drops.
    ///
    /// Postcondition: every type's `lifetimes` are the `#[generics]` lifetimes, in their order,
    /// whatever the type mentions, so a module with a lifetime makes every type capture; and its
    /// `params` are those of `params`, in their order, each with its kind.
    pub fn new(
        module: &Ident,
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
                    params: params
                        .get(item.ident())
                        .into_iter()
                        .flatten()
                        .map(|param| ModuleParam::new(param, &module_generics))
                        .collect(),
                    lifetimes: lifetimes.clone(),
                    kind,
                };
                (item.ident().clone(), name)
            })
            .collect();

        Self {
            inner_module: inner_module_ident(module),
            types,
        }
    }

    /// The path of the inner item `ident`, as `transfers_types::Amount`, under the span of `ident`.
    /// It resolves in the author's module, and in the inner one through its `use super::*`.
    pub fn inner_path(&self, ident: &Ident) -> Path {
        let mut module = self.inner_module.clone();
        module.set_span(ident.span());
        parse_quote!(#module::#ident)
    }

    /// The module type named `ident`, if there is one.
    pub fn get(&self, ident: &Ident) -> Option<&ModuleTypeName> {
        self.types.get(ident)
    }
}

impl ModuleParam {
    /// The parameter that `ident` names, as the inference records it: [`CONTEXT_MENTION`], one of
    /// `module_generics`, or else an abstract type.
    fn new(ident: &Ident, module_generics: &[GenericParam]) -> Self {
        if ident == CONTEXT_MENTION {
            return Self::Context;
        }

        let declaration = module_generics.iter().find(|param| match param {
            GenericParam::Type(param) => param.ident == *ident,
            GenericParam::Const(param) => param.ident == *ident,
            GenericParam::Lifetime(_) => false,
        });
        match declaration {
            Some(declaration) => Self::Generic {
                ident: ident.clone(),
                declaration: Box::new(declaration.clone()),
            },
            None => Self::AbstractType(ident.clone()),
        }
    }

    /// The parameter as an inner item declares it, without a default: the context as `context`, and
    /// a const module generic with its type, as `const N: usize`.
    pub fn declared(&self, context: &Ident) -> GenericParam {
        match self {
            Self::Context => parse_quote!(#context),
            Self::AbstractType(ident) => parse_quote!(#ident),
            Self::Generic { declaration, .. } => strip_bounds(declaration),
        }
    }

    /// The parameter as an argument of an inner item, with the context as `context`.
    pub fn argument(&self, context: &Ident) -> GenericArgument {
        match self {
            Self::Context => parse_quote!(#context),
            Self::AbstractType(ident) | Self::Generic { ident, .. } => parse_quote!(#ident),
        }
    }
}

impl ModuleTypeName {
    /// The type and const module generics among the type's parameters, in order, each with its name
    /// and its declaration. The type's alias takes them after `Context`, so a reference over `Self`
    /// names them after `Self`, as `Amount<Self, T, N>`. A capturing type has every one of them.
    pub fn module_generics(&self) -> impl Iterator<Item = (&Ident, &GenericParam)> {
        self.params.iter().filter_map(|param| match param {
            ModuleParam::Generic { ident, declaration } => Some((ident, &**declaration)),
            _ => None,
        })
    }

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

    /// Whether the type is an inner item, which the inner module holds: a struct or an enum with
    /// parameters.
    pub fn has_inner_item(&self) -> bool {
        self.has_params() && matches!(self.kind, ModuleTypeKind::Item)
    }
}

/// A `#[generics]` parameter without its bounds, which the inner items and the aliases declare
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

/// A generic parameter without its bounds or default, as a type alias declares it without
/// triggering `type_alias_bounds`.
pub fn strip_bounds(param: &GenericParam) -> GenericParam {
    match param {
        GenericParam::Type(param) => {
            let ident = &param.ident;
            parse_quote!(#ident)
        }
        GenericParam::Lifetime(param) => {
            let lifetime = &param.lifetime;
            parse_quote!(#lifetime)
        }
        GenericParam::Const(param) => GenericParam::Const(syn::ConstParam {
            default: None,
            eq_token: None,
            ..param.clone()
        }),
    }
}

/// `generics` without the parameters' defaults, which Rust rejects on an impl.
pub fn without_defaults(mut generics: Generics) -> Generics {
    for param in &mut generics.params {
        match param {
            GenericParam::Type(param) => {
                param.eq_token = None;
                param.default = None;
            }
            GenericParam::Const(param) => {
                param.eq_token = None;
                param.default = None;
            }
            GenericParam::Lifetime(_) => {}
        }
    }

    generics
}
