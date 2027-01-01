use syn::punctuated::Punctuated;
use syn::token::{Comma, Plus};
use syn::{Attribute, GenericParam, Ident, Lifetime, TypeParamBound};

use crate::types::attributes::FunctionAttributes;

/// The companion attributes on a `#[cgp_module]` module, which apply to every item in it.
#[derive(Clone)]
pub struct ModuleAttributes {
    /// The attributes `#[cgp_fn]` also takes, with the same meaning.
    pub function: FunctionAttributes,
    /// The `#[generics]` parameters, which both traits take, and both impls without their defaults.
    pub generics: Vec<GenericParam>,
}

impl ModuleAttributes {
    /// Parses the module's attributes, `#[generics]` first and the rest as a `#[cgp_fn]`'s.
    pub fn parse(attributes: Vec<Attribute>) -> syn::Result<Self> {
        let mut generics = Vec::new();
        let mut rest = Vec::new();

        for attribute in attributes {
            if attribute.path().is_ident("generics") {
                let params = attribute
                    .parse_args_with(Punctuated::<GenericParam, Comma>::parse_terminated)?;
                generics.extend(params);
            } else {
                rest.push(attribute);
            }
        }

        Ok(Self {
            function: FunctionAttributes::parse(rest)?,
            generics,
        })
    }

    /// The names of the type and const `#[generics]` parameters, which share the namespace of
    /// types.
    pub fn generic_idents(&self) -> Vec<Ident> {
        self.generics
            .iter()
            .filter_map(|param| match param {
                GenericParam::Type(param) => Some(param.ident.clone()),
                GenericParam::Const(param) => Some(param.ident.clone()),
                GenericParam::Lifetime(_) => None,
            })
            .collect()
    }

    /// The `#[generics]` lifetimes.
    pub fn generic_lifetimes(&self) -> Vec<Lifetime> {
        self.generics
            .iter()
            .filter_map(|param| match param {
                GenericParam::Lifetime(param) => Some(param.lifetime.clone()),
                _ => None,
            })
            .collect()
    }
}

/// The companion attributes that apply to a whole module, which an item inside it cannot carry.
pub const MODULE_LEVEL_ATTRIBUTES: &[&str] = &[
    "uses",
    "use_type",
    "extend",
    "extend_where",
    "impl_generics",
    "use_provider",
    "handle_error",
    "handle_log",
    "generics",
];

/// The bounds that the `#[bounds(...)]` attributes in `attrs` give a module type's associated
/// type, or `None` when it has none.
pub fn parse_type_bounds(
    attrs: &[Attribute],
) -> syn::Result<Option<Punctuated<TypeParamBound, Plus>>> {
    let mut bounds: Option<Punctuated<TypeParamBound, Plus>> = None;

    for attribute in attrs {
        if attribute.path().is_ident("bounds") {
            let parsed =
                attribute.parse_args_with(Punctuated::<TypeParamBound, Comma>::parse_terminated)?;
            bounds.get_or_insert_with(Punctuated::new).extend(parsed);
        }
    }

    Ok(bounds)
}
