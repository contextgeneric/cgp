use syn::visit_mut::VisitMut;
use syn::{GenericArgument, GenericParam, Generics, Item, ItemType, Type, Visibility, parse_quote};

use crate::types::attributes::UseTypeAttribute;
use crate::types::cgp_module::{
    INNER_CONTEXT_PARAM, ModuleTypeItem, ModuleTypeName, ModuleTypeNames, RewriteModuleTypes,
    strip_bounds,
};
use crate::visitors::SubstituteAbstractTypes;

/// The item that a struct or an enum with parameters becomes in the inner module, or `None` for any
/// other module type.
///
/// The item keeps its name. It declares the module's lifetimes, then its own lifetimes, then its
/// parameters, then its own type and const parameters; among its parameters, `Self` becomes
/// `__Context__` and a const module generic keeps its type, as `const N: usize`.
/// [`RewriteModuleTypes`] rewrites the module types and `Self` in its body. The item loses
/// `#[bounds]`, which belongs to the associated type. It and its fields take the visibility that
/// gives them the same reach one level deeper, as `pub(super)` for a private one.
///
/// Precondition: `names` holds `item`, as `ModuleTypeNames::new` over the module's types gives it.
/// Postcondition: the result's body names no module type with parameters bare.
pub fn inner_item(item: &ModuleTypeItem, names: &ModuleTypeNames) -> Option<Item> {
    let name = &names.types[item.ident()];
    if !name.has_inner_item() {
        return None;
    }

    let mut item = without_bounds_attribute(item);
    let (ident, generics, vis) = match &mut item {
        Item::Struct(inner) => {
            for field in inner.fields.iter_mut() {
                raise_visibility(&mut field.vis);
            }
            (&inner.ident, &mut inner.generics, &mut inner.vis)
        }
        Item::Enum(inner) => (&inner.ident, &mut inner.generics, &mut inner.vis),
        _ => unreachable!("only a struct or an enum is an inner item"),
    };
    insert_params(generics, name, ident.span());
    raise_visibility(vis);

    rewrite_body(&mut item, names);
    Some(item)
}

/// The item of a module type without parameters, which stays in the author's module under its own
/// name, or `None` for a type with parameters. Its body takes the same rewrite as
/// [`inner_item`]'s, and it loses `#[bounds]` too.
///
/// Precondition: `names` holds `item`.
pub fn plain_item(item: &ModuleTypeItem, names: &ModuleTypeNames) -> Option<Item> {
    if names.types[item.ident()].has_params() {
        return None;
    }

    let mut item = without_bounds_attribute(item);
    rewrite_body(&mut item, names);
    Some(item)
}

/// `item` as written, without `#[bounds]`.
fn without_bounds_attribute(item: &ModuleTypeItem) -> Item {
    let mut item = item.to_item();
    match &mut item {
        Item::Struct(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        Item::Enum(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        Item::Type(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        _ => {}
    }
    item
}

/// Rewrites the module types and `Self` in the body of `item`, with `Self` as `__Context__`.
fn rewrite_body(item: &mut Item, names: &ModuleTypeNames) {
    let context = syn::Ident::new(INNER_CONTEXT_PARAM, proc_macro2::Span::call_site());
    RewriteModuleTypes::in_type_body(names, &context).visit_item_mut(item);
}

/// Gives an item or a field that moves into the inner module the same reach as before: a private
/// one becomes `pub(super)`, and a path that starts with `super` gets one more, as `pub(super)`
/// becomes `pub(in super::super)`. `pub`, `pub(crate)`, and a path from the crate's root stay.
fn raise_visibility(vis: &mut Visibility) {
    match vis {
        Visibility::Inherited => *vis = parse_quote!(pub(super)),
        Visibility::Restricted(restricted) => {
            let path = &restricted.path;
            if path.is_ident("self") {
                *vis = parse_quote!(pub(super));
            } else if path
                .segments
                .first()
                .is_some_and(|segment| segment.ident == "super")
            {
                *vis = parse_quote!(pub(in super::#path));
            }
        }
        Visibility::Public(_) => {}
    }
}

/// The alias a capturing module type gets, with its own name and visibility. The alias declares the
/// module's lifetimes, its own lifetimes, `Context`, every type and const module generic, then its
/// own type and const parameters, as `Tag<'a, Context, T, const N: usize>`. Its body is the inner
/// item, or the alias's own body, over the context's projections, with `Self` as `Context`, as
/// `tags_types::Tag<'a, <Context as HasCurrencyType>::Currency, T, N>`. The module generics keep
/// their `#[generics]` defaults when the type has no type or const parameters of its own, since
/// Rust rejects a defaulted parameter before one without a default. A type without parameters gets
/// no alias. An alias that leaves `Context` or a module generic unused fails with `E0091`, and an
/// inner item that leaves a module generic or lifetime unused fails with `E0392`; the user fixes
/// either with a `PhantomData` field, as the module-generics design leaves to the user.
///
/// `context_specs` are the module's `#[use_type]` imports grounded on `Context`, as
/// `UseTypeAttributes::resolved_specs_for` gives them. The alias carries the item's doc comment and
/// `#[cfg]`, never its derives, and a private alias carries `#[allow(dead_code)]`, since a private
/// type that only an inner item names leaves its alias unused.
///
/// Precondition: `names` holds `item`, and `context_specs` import every abstract type its
/// parameters name.
/// Postcondition: the alias declares the module's lifetimes, its own lifetimes, `Context`, every
/// type and const module generic, then its own type and const parameters; its body names no bare
/// `Self` and no module type with parameters.
pub fn context_alias(
    item: &ModuleTypeItem,
    context_specs: &[UseTypeAttribute],
    names: &ModuleTypeNames,
) -> Option<ItemType> {
    let ident = item.ident();
    let name = &names.types[ident];
    if !name.has_params() {
        return None;
    }

    let own_generics = item.generics();

    let context: syn::Ident = parse_quote!(Context);
    let mut body: Type = match item {
        ModuleTypeItem::Alias(alias) => (*alias.ty).clone(),
        _ => {
            let inner = names.inner_path(ident);
            let args = inner_args(own_generics, name, &context);
            parse_quote!(#inner <#(#args),*>)
        }
    };

    RewriteModuleTypes::in_type_body(names, &context).visit_type_mut(&mut body);
    SubstituteAbstractTypes::new(context_specs).visit_type_mut(&mut body);

    // The lifetimes come first, so syn prints the parameters in the order they are pushed.
    let (lifetimes, others): (Vec<_>, Vec<_>) = own_generics
        .params
        .iter()
        .map(strip_bounds)
        .partition(|param| matches!(param, GenericParam::Lifetime(_)));
    let keep_defaults = !own_generics
        .params
        .iter()
        .any(|param| !matches!(param, GenericParam::Lifetime(_)));
    let module_generics = name.module_generics().map(|(_, declaration)| {
        if keep_defaults {
            declaration.clone()
        } else {
            strip_bounds(declaration)
        }
    });
    let mut alias_generics = Generics::default();
    alias_generics.params.extend(
        name.lifetimes
            .iter()
            .map(|lifetime| -> GenericParam { parse_quote!(#lifetime) }),
    );
    alias_generics.params.extend(lifetimes);
    // Every capturing type takes the context, under the type's own span, so rustc's `E0091` for an
    // unused context names the user's type.
    let context = syn::Ident::new("Context", ident.span());
    alias_generics.params.push(parse_quote!(#context));
    alias_generics.params.extend(module_generics);
    alias_generics.params.extend(others);

    let carried = item
        .attrs()
        .iter()
        .filter(|attr| attr.path().is_ident("doc") || attr.path().is_ident("cfg"));
    let allow =
        (!item.is_public()).then(|| -> syn::Attribute { parse_quote!(#[allow(dead_code)]) });
    let vis = item.vis();

    Some(parse_quote! {
        #(#carried)*
        #allow
        #vis type #ident #alias_generics = #body;
    })
}

/// The inner item's arguments in the alias's body: the module's lifetimes, the item's own
/// lifetimes, then its parameters, then its own type and const parameters, in the order
/// `inner_item` declares them, with the context as `context`.
fn inner_args(
    own_generics: &Generics,
    name: &ModuleTypeName,
    context: &syn::Ident,
) -> Vec<GenericArgument> {
    let lifetimes = name
        .lifetime_args()
        .chain(own_generics.lifetimes().map(|param| {
            let lifetime = &param.lifetime;
            parse_quote!(#lifetime)
        }));
    let inferred = name.params.iter().map(|param| param.argument(context));
    let own = own_generics.params.iter().filter_map(|param| match param {
        GenericParam::Type(param) => {
            let ident = &param.ident;
            Some(parse_quote!(#ident))
        }
        GenericParam::Const(param) => {
            let ident = &param.ident;
            Some(parse_quote!(#ident))
        }
        GenericParam::Lifetime(_) => None,
    });

    lifetimes.chain(inferred).chain(own).collect()
}

/// Inserts the module's lifetimes before the type's own, and `name`'s parameters after every
/// lifetime, before the first type or const parameter. `Self` becomes `__Context__` under `span`,
/// the type's own, so rustc's errors on it name the user's type, and a const module generic keeps
/// its type.
fn insert_params(generics: &mut Generics, name: &ModuleTypeName, span: proc_macro2::Span) {
    for (offset, lifetime) in name.lifetimes.iter().enumerate() {
        generics.params.insert(offset, parse_quote!(#lifetime));
    }

    let position = generics
        .params
        .iter()
        .position(|param| !matches!(param, GenericParam::Lifetime(_)))
        .unwrap_or(generics.params.len());

    let context = syn::Ident::new(INNER_CONTEXT_PARAM, span);
    for (offset, param) in name.params.iter().enumerate() {
        generics
            .params
            .insert(position + offset, param.declared(&context));
    }
}
