use syn::visit_mut::VisitMut;
use syn::{GenericArgument, GenericParam, Generics, Item, ItemType, Type, parse_quote};

use crate::names::hidden_type_ident;
use crate::types::attributes::UseTypeAttribute;
use crate::types::cgp_module::{
    HIDDEN_CONTEXT_PARAM, ModuleTypeItem, ModuleTypeName, ModuleTypeNames, RewriteInTypeDefs,
};
use crate::visitors::SubstituteAbstractTypes;

/// The item a module type emits inside the module, or `None` for a type alias with parameters,
/// which becomes its context alias alone.
///
/// A struct or an enum with parameters becomes its hidden item, `__Amount`, marked
/// `#[doc(hidden)]`. The hidden item declares the module's lifetimes, then its own lifetimes, then
/// its parameters, then its own type and const parameters; among its parameters, `Self` becomes
/// `__Context__` and a const module generic keeps its type, as `const N: usize`.
/// [`RewriteInTypeDefs`] rewrites the module types and `Self` in its body. A type without
/// parameters keeps its name and takes the same body rewrite. Either one loses `#[bounds]`, which
/// belongs to the associated type.
///
/// Precondition: `names` holds `item`, as `ModuleTypeNames::new` over the module's types gives it.
/// Postcondition: the result's body names no module type with parameters bare.
pub fn hidden_item(item: &ModuleTypeItem, names: &ModuleTypeNames) -> Option<Item> {
    let name = &names.types[item.ident()];
    if !name.has_hidden_item() && name.has_params() {
        return None;
    }

    let mut item = item.to_item();
    let rewrite_body = |item: &mut Item| RewriteInTypeDefs::new(names).visit_item_mut(item);

    match &mut item {
        Item::Struct(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        Item::Enum(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        Item::Type(inner) => inner.attrs.retain(|attr| !attr.path().is_ident("bounds")),
        _ => {}
    }

    if !name.has_params() {
        rewrite_body(&mut item);
        return Some(item);
    }

    let (ident, generics, attrs) = match &mut item {
        Item::Struct(inner) => (&mut inner.ident, &mut inner.generics, &mut inner.attrs),
        Item::Enum(inner) => (&mut inner.ident, &mut inner.generics, &mut inner.attrs),
        _ => unreachable!("only a struct or an enum has a hidden item"),
    };

    let span = ident.span();
    insert_params(generics, name, names, span);
    *ident = hidden_type_ident(ident);
    attrs.push(parse_quote!(#[doc(hidden)]));

    rewrite_body(&mut item);
    Some(item)
}

/// The alias a capturing module type gets, with its own name and visibility. The alias declares
/// the module's lifetimes, its own lifetimes, `Context`, every type and const module generic, then
/// its own type and const parameters, as `Tag<'a, Context, T, const N: usize>`. Its body is the
/// hidden item, or the alias's own body, over the context's projections, with `Self` as `Context`,
/// as `__Tag<'a, <Context as HasCurrencyType>::Currency, T, N>`. The module generics keep their
/// `#[generics]` defaults when the type has no type or const parameters of its own, since Rust
/// rejects a defaulted parameter before one without a default. A type without parameters gets no
/// alias. An alias that leaves `Context` or a module generic unused fails with `E0091`, and a
/// hidden item that leaves a module generic or lifetime unused fails with `E0392`; the user fixes
/// either with a `PhantomData` field, as the module-generics design leaves to the user.
///
/// `context_specs` are the module's `#[use_type]` imports grounded on `Context`, as
/// `UseTypeAttributes::resolved_specs_for` gives them. The alias carries the item's doc comment and
/// `#[cfg]`, never its derives, and a private alias carries `#[allow(dead_code)]`, since a private
/// type that only a hidden item names leaves its alias unused.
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

    let mut body: Type = match item {
        ModuleTypeItem::Alias(alias) => (*alias.ty).clone(),
        _ => {
            let hidden = hidden_type_ident(ident);
            let args = hidden_args(own_generics, name);
            parse_quote!(#hidden <#(#args),*>)
        }
    };

    let context: syn::Ident = parse_quote!(Context);
    RewriteInTypeDefs::new(names)
        .with_context(context)
        .visit_type_mut(&mut body);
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
    let module_generics = names
        .module_generics_of(ident)
        .into_iter()
        .filter_map(|param| names.module_generic(&param).cloned())
        .map(|param| {
            if keep_defaults {
                param
            } else {
                strip_bounds(&param)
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

/// The hidden item's arguments in the alias's body: the module's lifetimes, the item's own
/// lifetimes, then its parameters, then its own type and const parameters, in the order
/// `hidden_item` declares them.
fn hidden_args(own_generics: &Generics, name: &ModuleTypeName) -> Vec<GenericArgument> {
    let lifetimes = name
        .lifetime_args()
        .chain(own_generics.lifetimes().map(|param| {
            let lifetime = &param.lifetime;
            parse_quote!(#lifetime)
        }));
    let inferred = name.params.iter().map(|param| parse_quote!(#param));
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
fn insert_params(
    generics: &mut Generics,
    name: &ModuleTypeName,
    names: &ModuleTypeNames,
    span: proc_macro2::Span,
) {
    for (offset, lifetime) in name.lifetimes.iter().enumerate() {
        generics.params.insert(offset, parse_quote!(#lifetime));
    }

    let position = generics
        .params
        .iter()
        .position(|param| !matches!(param, GenericParam::Lifetime(_)))
        .unwrap_or(generics.params.len());

    let context = syn::Ident::new(HIDDEN_CONTEXT_PARAM, span);
    for (offset, param) in name.params.iter().enumerate() {
        generics
            .params
            .insert(position + offset, names.declared_param(param, &context));
    }
}

/// A generic parameter without its bounds or default, as a type alias declares it without
/// triggering `type_alias_bounds`.
fn strip_bounds(param: &GenericParam) -> GenericParam {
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
