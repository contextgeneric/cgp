use std::collections::{BTreeMap, BTreeSet};

use quote::{ToTokens, quote};
use syn::visit::{self, Visit};
use syn::{Attribute, GenericParam, Generics, Ident, Lifetime, Type, TypePath, Visibility};

use crate::exports::CopyField;
use crate::types::attributes::{
    BuilderAttribute, BuilderChain, UseTypeAttributes, reject_composite_attributes,
};
use crate::types::cgp_module::{
    HIDDEN_CONTEXT_PARAM, MODULE_LEVEL_ATTRIBUTES, ModuleItems, ModuleTypeItem, parse_type_bounds,
};
use crate::types::getter::FieldMode;
use crate::types::implicits::{
    FieldRead, ImplicitArgField, ImplicitBound, ImplicitRead, ImplicitSource,
};

/// Rejects a function or a module type whose visibility is neither `pub` nor private.
///
/// Postcondition: `Ok` exactly when every function and module type in `items` is `pub` or
/// private.
pub fn reject_restricted_visibility(items: &ModuleItems) -> syn::Result<()> {
    let visibilities = items
        .functions
        .iter()
        .map(|item| &item.vis)
        .chain(items.types.iter().map(ModuleTypeItem::vis));

    for vis in visibilities {
        if let Visibility::Restricted(_) = vis {
            return Err(syn::Error::new_spanned(
                vis,
                "`#[cgp_module]` accepts only `pub` and private items; a restricted visibility \
                 such as `pub(crate)` is not supported",
            ));
        }
    }

    Ok(())
}

/// Rejects the builder attributes on the module itself: `#[builder]`, which goes on a public
/// function, and the composite's `#[use_builder]` and `#[finalize]`.
///
/// Postcondition: `Ok` exactly when `builder` and `finalize` are `None` and `use_builder` is
/// empty.
pub fn reject_module_builder_attributes(
    builder: Option<&BuilderAttribute>,
    use_builder: &[BuilderChain],
    finalize: Option<&Attribute>,
) -> syn::Result<()> {
    if let Some(builder) = builder {
        return Err(syn::Error::new_spanned(
            &builder.attribute,
            "`#[builder]` makes one function a builder step, so it goes on a `pub` function of \
             the module, not on the module",
        ));
    }

    reject_composite_attributes(use_builder, finalize, "`#[cgp_module]`")
}

/// Rejects the companion attributes on an item inside the module, `#[bounds]` on a function,
/// `#[bounds]` on a private module type, `#[builder]` on a private function, and the composite's
/// `#[use_builder]` and `#[finalize]` on a function.
///
/// Postcondition: `Ok` exactly when no function or module type carries an attribute of
/// `MODULE_LEVEL_ATTRIBUTES`, no function carries `#[bounds]`, `#[use_builder]`, or
/// `#[finalize]`, every function with `#[builder]` is `pub`, and every module type with
/// `#[bounds]` is `pub`.
pub fn reject_item_attributes(items: &ModuleItems) -> syn::Result<()> {
    for item in &items.functions {
        reject_module_level_attributes(&item.attrs)?;

        if let Some(attribute) = find_attribute(&item.attrs, "builder")
            && !matches!(item.vis, Visibility::Public(_))
        {
            return Err(syn::Error::new_spanned(
                attribute,
                "`#[builder]` generates a public builder trait, so it goes on a `pub` function of \
                 the module; a private function belongs to the module's private trait",
            ));
        }

        for name in ["use_builder", "finalize"] {
            if let Some(attribute) = find_attribute(&item.attrs, name) {
                return Err(syn::Error::new_spanned(
                    attribute,
                    format!(
                        "`#[{name}]` belongs to a `#[cgp_builder]` function; a `#[cgp_module]` \
                         function does not take it"
                    ),
                ));
            }
        }

        if let Some(attribute) = find_attribute(&item.attrs, "bounds") {
            return Err(syn::Error::new_spanned(
                attribute,
                "`#[bounds]` declares the bounds of a module type's associated type, so it goes \
                 on a `pub` struct, enum, or type alias, not on a function",
            ));
        }
    }

    for item in &items.types {
        reject_module_level_attributes(item.attrs())?;

        if !item.is_public()
            && let Some(attribute) = find_attribute(item.attrs(), "bounds")
        {
            return Err(syn::Error::new_spanned(
                attribute,
                "`#[bounds]` declares the bounds of the type's associated type, which only a \
                 `pub` module type has",
            ));
        }

        parse_type_bounds(item.attrs())?;
    }

    Ok(())
}

fn reject_module_level_attributes(attrs: &[Attribute]) -> syn::Result<()> {
    for name in MODULE_LEVEL_ATTRIBUTES {
        if let Some(attribute) = find_attribute(attrs, name) {
            return Err(syn::Error::new_spanned(
                attribute,
                format!(
                    "`#[{name}]` applies to every item of a `#[cgp_module]` module; write it on \
                     the module instead"
                ),
            ));
        }
    }

    Ok(())
}

fn find_attribute<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    attrs
        .iter()
        .find(|attribute| attribute.path().is_ident(name))
}

/// Rejects a `pub` module type with a lifetime parameter, whose associated type would need
/// `where Self: 'a` bounds that the user did not write.
///
/// Postcondition: `Ok` exactly when no `pub` module type declares a lifetime parameter.
pub fn reject_public_lifetimes(items: &ModuleItems) -> syn::Result<()> {
    for item in items.types.iter().filter(|item| item.is_public()) {
        if let Some(lifetime) = item.generics().lifetimes().next() {
            return Err(syn::Error::new_spanned(
                lifetime,
                "a `pub` module type cannot take a lifetime parameter, since its associated type \
                 would need bounds the module does not write; make the type private, or remove \
                 the lifetime",
            ));
        }
    }

    Ok(())
}

/// The parameter that every module type's alias declares for the context, as `Amount<Context>`, so
/// no module type and no type parameter beside it may take its name.
pub const ALIAS_CONTEXT_PARAM: &str = "Context";

/// What [`ReservedNames::parameter_kind`] calls an imported alias.
const IMPORTED_ALIAS: &str = "an abstract type the module imports";

/// The names that a module item must not take.
pub struct ReservedNames<'a> {
    /// The generated trait's name.
    pub trait_ident: &'a Ident,
    /// The module's imports, which `#[handle_error]`'s `Error` import has joined.
    pub use_type: &'a UseTypeAttributes,
    /// The type and const `#[generics]` parameters.
    pub module_generics: &'a [Ident],
    /// The `#[generics]` lifetimes.
    pub module_lifetimes: &'a [Lifetime],
}

impl ReservedNames<'_> {
    /// What `ident` names among the module's parameters, when it names one.
    fn parameter_kind(&self, ident: &Ident) -> Option<&'static str> {
        let imported = self
            .use_type
            .attributes
            .iter()
            .flat_map(|spec| &spec.type_idents)
            .any(|type_ident| type_ident.alias_ident() == ident);

        if imported {
            Some(IMPORTED_ALIAS)
        } else if self.module_generics.contains(ident) {
            Some("a `#[generics]` parameter")
        } else {
            None
        }
    }

    /// The imported associated type whose own name is `ident`, renamed or not.
    fn imported_type_named(&self, ident: &Ident) -> Option<String> {
        self.use_type.attributes.iter().find_map(|spec| {
            spec.type_idents
                .iter()
                .find(|type_ident| type_ident.type_ident == *ident)
                .map(|_| spec.trait_path.ident().to_string())
        })
    }
}

/// Rejects each name that would mean two things in the expansion.
///
/// Postcondition: `Ok` exactly when each of these holds:
/// - no two module types and no two functions share a name;
/// - no module type is named `Context`, the trait's name, an imported alias, a `#[generics]`
///   parameter, or the own name of an imported associated type;
/// - no `#[generics]` parameter is named `Context`, which every alias declares beside it
///   (`E0403`), or like an imported alias, whose name the module's types and functions would
///   read as the import;
/// - no module type, `#[generics]` parameter, or imported alias is named `__Context__`, the hidden
///   items' context parameter;
/// - no module type's own type parameter is named `Context`, or takes an alias's, a
///   `#[generics]` parameter's, or a module type's name, which the rewrite of the type's body
///   would read as that module type;
/// - no module type's own lifetime or const parameter takes a `#[generics]` parameter's name,
///   which the hidden item and the alias declare beside it (`E0403`);
/// - no item takes the hidden name `__T` of a module type `T`;
/// - no function's generic parameter takes a module type's name.
pub fn reject_name_collisions(items: &ModuleItems, reserved: &ReservedNames) -> syn::Result<()> {
    reject_duplicates(items.types.iter().map(ModuleTypeItem::ident))?;
    reject_duplicates(items.functions.iter().map(|item| &item.sig.ident))?;

    if let Some(param_ident) = reserved
        .module_generics
        .iter()
        .find(|param| *param == ALIAS_CONTEXT_PARAM)
    {
        return Err(syn::Error::new_spanned(
            param_ident,
            "a `#[generics]` parameter cannot be named `Context`, which names the context \
             parameter of the module's type aliases; rename it",
        ));
    }

    if let Some(param_ident) = reserved
        .module_generics
        .iter()
        .find(|param| reserved.parameter_kind(param) == Some(IMPORTED_ALIAS))
    {
        return Err(syn::Error::new_spanned(
            param_ident,
            format!(
                "the `#[generics]` parameter `{param_ident}` takes the name of an abstract type \
                 the module imports; rename one of them"
            ),
        ));
    }

    let imported_aliases = reserved
        .use_type
        .attributes
        .iter()
        .flat_map(|spec| &spec.type_idents)
        .map(|type_ident| type_ident.alias_ident());
    if let Some(name) = reserved
        .module_generics
        .iter()
        .chain(imported_aliases)
        .chain(items.types.iter().map(ModuleTypeItem::ident))
        .find(|name| *name == HIDDEN_CONTEXT_PARAM)
    {
        return Err(syn::Error::new_spanned(
            name,
            "a module type, a `#[generics]` parameter, or an imported alias cannot be named \
             `__Context__`, which names the context parameter of the module's hidden items; rename it",
        ));
    }

    let type_names: BTreeSet<String> = items
        .types
        .iter()
        .map(|item| item.ident().to_string())
        .collect();

    for item in &items.types {
        let ident = item.ident();

        if ident == ALIAS_CONTEXT_PARAM {
            return Err(syn::Error::new_spanned(
                ident,
                "a module type cannot be named `Context`, which names the context parameter of \
                 the module's type aliases",
            ));
        }

        if ident == reserved.trait_ident {
            return Err(syn::Error::new_spanned(
                ident,
                format!(
                    "the module type `{ident}` takes the name of the module's trait; rename it, \
                     or name the trait with `#[cgp_module(Name)]`"
                ),
            ));
        }

        if let Some(kind) = reserved.parameter_kind(ident) {
            return Err(syn::Error::new_spanned(
                ident,
                format!("the module type `{ident}` takes the name of {kind}; rename it"),
            ));
        }

        if let Some(trait_ident) = reserved.imported_type_named(ident) {
            return Err(syn::Error::new_spanned(
                ident,
                format!(
                    "the module type `{ident}` takes the name of the associated type \
                     `{trait_ident}.{ident}` the module imports, which makes `Self::{ident}` \
                     ambiguous; rename it"
                ),
            ));
        }

        for param in item.generics().lifetimes() {
            let lifetime = &param.lifetime;
            if reserved.module_lifetimes.contains(lifetime) {
                return Err(syn::Error::new_spanned(
                    lifetime,
                    format!(
                        "the lifetime `{lifetime}` of `{ident}` takes the name of a `#[generics]` \
                         lifetime, which every module type takes; rename it"
                    ),
                ));
            }
        }

        for param in item.generics().const_params() {
            let param_ident = &param.ident;
            if reserved.module_generics.contains(param_ident) {
                return Err(syn::Error::new_spanned(
                    param_ident,
                    format!(
                        "the const parameter `{param_ident}` of `{ident}` takes the name of a \
                         `#[generics]` parameter; rename it"
                    ),
                ));
            }
        }

        for param in item.generics().type_params() {
            let param_ident = &param.ident;

            if param_ident == ALIAS_CONTEXT_PARAM {
                return Err(syn::Error::new_spanned(
                    param_ident,
                    format!(
                        "the type parameter `Context` of `{ident}` takes the name of the context \
                         parameter of the module's type aliases; rename it"
                    ),
                ));
            }

            if let Some(kind) = reserved.parameter_kind(param_ident) {
                return Err(syn::Error::new_spanned(
                    param_ident,
                    format!(
                        "the type parameter `{param_ident}` takes the name of {kind}; rename it"
                    ),
                ));
            }

            if type_names.contains(&param_ident.to_string()) {
                return Err(syn::Error::new_spanned(
                    param_ident,
                    format!(
                        "the type parameter `{param_ident}` of `{ident}` takes the name of a \
                         module type; rename it"
                    ),
                ));
            }
        }
    }

    let item_idents = items
        .types
        .iter()
        .map(ModuleTypeItem::ident)
        .chain(items.functions.iter().map(|item| &item.sig.ident));

    for ident in item_idents {
        let name = ident.to_string();
        if let Some(type_name) = name.strip_prefix("__")
            && type_names.contains(type_name)
        {
            return Err(syn::Error::new_spanned(
                ident,
                format!(
                    "`{ident}` is the hidden name the module gives the type `{type_name}`; \
                     rename it"
                ),
            ));
        }
    }

    for item in &items.functions {
        for param in &item.sig.generics.params {
            let param_ident = match param {
                GenericParam::Type(param) => &param.ident,
                GenericParam::Const(param) => &param.ident,
                GenericParam::Lifetime(_) => continue,
            };

            if type_names.contains(&param_ident.to_string()) {
                let fn_ident = &item.sig.ident;
                return Err(syn::Error::new_spanned(
                    param_ident,
                    format!(
                        "the generic parameter `{param_ident}` of `{fn_ident}` takes the name of a \
                         module type; rename it"
                    ),
                ));
            }
        }
    }

    Ok(())
}

fn reject_duplicates<'a>(idents: impl Iterator<Item = &'a Ident>) -> syn::Result<()> {
    let mut seen = BTreeSet::new();

    for ident in idents {
        if !seen.insert(ident.to_string()) {
            return Err(syn::Error::new_spanned(
                ident,
                format!(
                    "the module declares `{ident}` twice; each module item needs its own name, \
                     even under exclusive `#[cfg]`s"
                ),
            ));
        }
    }

    Ok(())
}

/// Rejects an `#[implicit]` argument whose type, getter, or source names a generic parameter of its
/// function: its field or getter bound goes on the impl, where the method's parameters are not in
/// scope.
///
/// Postcondition: `Ok` exactly when, for each argument of `args`, neither its type nor its getter
/// holds a type path whose first segment is one of the type or const parameters of `generics`, and
/// the type of its source holds neither such a path nor one of the lifetimes of `generics`. A const
/// parameter in an expression, as `[u8; N]`, and a lifetime in an argument's own type are left to
/// the compiler, whose error is at the argument.
pub fn reject_implicit_method_generics(
    generics: &Generics,
    args: &[ImplicitArgField],
) -> syn::Result<()> {
    for arg in args {
        let arg_name = &arg.field.field_name;

        let mut finder = GenericFinder::new(generics);
        match &arg.field.read {
            ImplicitRead::Field => {}
            ImplicitRead::Value(getter) | ImplicitRead::Borrow(getter) => finder.visit_type(getter),
        }
        finder.visit_type(&arg.arg_type);

        if let Some(generic) = finder.param {
            return Err(syn::Error::new_spanned(
                &arg.arg_type,
                format!(
                    "the implicit argument `{arg_name}` names the function's generic parameter \
                     `{generic}`, which the module's shared `where` clause cannot see; read the \
                     field with a concrete type"
                ),
            ));
        }

        if let ImplicitSource::Argument { name, owner, .. } = &arg.source {
            let mut finder = GenericFinder::new(generics);
            finder.visit_type(owner);

            let generic = finder.param.map(|param| param.to_string());
            let lifetime = finder.lifetime.map(|lifetime| lifetime.to_string());

            if let Some(generic) = generic.or(lifetime) {
                return Err(syn::Error::new_spanned(
                    name,
                    format!(
                        "the type of `{name}`, the source of the implicit argument `{arg_name}`, \
                         names the function's generic parameter `{generic}`, which the module's \
                         shared `where` clause cannot see; declare the parameter in the module's \
                         `#[generics]`, or give `{name}` a concrete type"
                    ),
                ));
            }
        }
    }

    Ok(())
}

/// Finds the first type or const parameter, and the first lifetime, of `generics` in a type.
struct GenericFinder<'a> {
    generics: &'a Generics,
    param: Option<Ident>,
    lifetime: Option<Lifetime>,
}

impl<'a> GenericFinder<'a> {
    fn new(generics: &'a Generics) -> Self {
        Self {
            generics,
            param: None,
            lifetime: None,
        }
    }
}

impl<'ast> Visit<'ast> for GenericFinder<'_> {
    fn visit_type_path(&mut self, node: &'ast TypePath) {
        if self.param.is_none()
            && node.qself.is_none()
            && let Some(first) = node.path.segments.first()
            && self.generics.params.iter().any(|param| match param {
                GenericParam::Type(param) => param.ident == first.ident,
                GenericParam::Const(param) => param.ident == first.ident,
                GenericParam::Lifetime(_) => false,
            })
        {
            self.param = Some(first.ident.clone());
            return;
        }

        visit::visit_type_path(self, node);
    }

    fn visit_lifetime(&mut self, node: &'ast Lifetime) {
        if self.lifetime.is_none()
            && self
                .generics
                .lifetimes()
                .any(|param| param.lifetime == *node)
        {
            self.lifetime = Some(node.clone());
        }
    }
}

/// The type an implicit argument's `HasField` bound fixes the field's value to, or `None` when
/// the bound only asks for a conversion, as a `&str` or a `&[T]` argument's does.
///
/// Postcondition: `None` exactly when the bound `HasFieldBound` emits for `field` names no
/// `Value = ...` equality, and otherwise the type of that equality.
pub fn pinned_field_type(field: &FieldRead) -> Option<&Type> {
    let is_str = field.field_type.to_token_stream().to_string() == "str";

    match field.field_mode {
        FieldMode::Slice => None,
        FieldMode::Str | FieldMode::OptionStr if is_str => None,
        _ => Some(&field.field_type),
    }
}

/// The key under which the conflict check compares a bound's pinned field type: the type that has
/// the field, the named getter, and the field's name, each by its tokens.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct ImplicitFieldKey {
    owner: String,
    /// `None` for a bare argument, whether it borrows the field or copies it.
    getter: Option<String>,
    field_name: String,
}

impl ImplicitFieldKey {
    fn new(bound: &ImplicitBound) -> Self {
        let copy_field = quote!(#CopyField).to_string();
        let getter = match &bound.field.read {
            ImplicitRead::Field => None,
            ImplicitRead::Value(getter) | ImplicitRead::Borrow(getter) => {
                Some(getter.to_token_stream().to_string()).filter(|getter| *getter != copy_field)
            }
        };

        Self {
            owner: bound.owner.to_token_stream().to_string(),
            getter,
            field_name: bound.field.field_name.to_string(),
        }
    }
}

/// Rejects two implicit arguments, from any functions of the module, that fix one field's value
/// to different types, which would give the shared `where` clause two equality bounds on the
/// field (`E0284`). Fields of one name on two types do not conflict.
///
/// Postcondition: `Ok` exactly when, for each key, every `pinned_field_type` among `bounds` with
/// that key is the same type, compared by its tokens.
pub fn reject_conflicting_implicit_fields(bounds: &[ImplicitBound]) -> syn::Result<()> {
    let mut pinned: BTreeMap<ImplicitFieldKey, String> = BTreeMap::new();

    for bound in bounds {
        let field = &bound.field;
        let Some(field_type) = pinned_field_type(field) else {
            continue;
        };

        let key = ImplicitFieldKey::new(bound);
        let tokens = field_type.to_token_stream().to_string();

        match pinned.get(&key) {
            Some(first) if *first != tokens => {
                let field_name = &field.field_name;
                return Err(syn::Error::new_spanned(
                    field_name,
                    format!(
                        "the implicit argument `{field_name}` reads its field as `{tokens}` here \
                         and as `{first}` in another function; every function of a module must \
                         read a field as one type"
                    ),
                ));
            }
            Some(_) => {}
            None => {
                pinned.insert(key, tokens);
            }
        }
    }

    Ok(())
}
