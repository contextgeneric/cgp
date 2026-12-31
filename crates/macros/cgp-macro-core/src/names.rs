//! Each function that starts from a name drops its `r#`, since it cannot stand inside a longer
//! identifier, and keeps its span.

use proc_macro2::Span;
use quote::format_ident;
use syn::ext::IdentExt;
use syn::{Error, Ident, parse_str};

/// The name of an item made from a function, a module, or a method: `name` in PascalCase, without
/// `r#` and with the span of `name`. So `fn rectangle_area` gives the trait `RectangleArea`, and
/// `fn r#type` gives `Type`.
///
/// Errors: a `name` whose PascalCase form is no identifier, as `2d` for `_2d`. The message ends
/// with `remedy`, which says how to give the item another name.
pub fn pascal_case_ident(name: &Ident, remedy: &str) -> syn::Result<Ident> {
    let pascal_case: String = name
        .unraw()
        .to_string()
        .split('_')
        .flat_map(|word| {
            let mut letters = word.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters)
        })
        .collect();

    let mut ident: Ident = parse_str(&pascal_case).map_err(|_| {
        Error::new(
            name.span(),
            format!("`{name}` gives no name in PascalCase; {remedy}"),
        )
    })?;
    ident.set_span(name.span());

    Ok(ident)
}

/// The name of a component's key: `GreeterComponent` for the provider trait `Greeter`.
pub fn component_ident(provider_trait: &Ident) -> Ident {
    format_ident!("{}Component", provider_trait)
}

/// The name of an abstract type's provider trait: `NameTypeProvider` for the type `Name`.
pub fn type_provider_ident(assoc_type: &Ident) -> Ident {
    format_ident!("{}TypeProvider", assoc_type)
}

/// The name of a getter's provider trait: `NameGetter` for the trait `HasName`. The result is
/// `None` unless `Has` is a word of its own before an identifier, which rules out `Hashes` and
/// `Has2dView`.
pub fn getter_provider_ident(consumer_trait: &Ident) -> Option<Ident> {
    let name = consumer_trait.unraw().to_string();
    let rest = name.strip_prefix("Has")?;

    if rest.starts_with(char::is_lowercase) {
        return None;
    }

    let field: Ident = parse_str(rest).ok()?;

    Some(format_ident!(
        "{}Getter",
        field,
        span = consumer_trait.span()
    ))
}

/// The name of a component's dyn-compatible trait: `DynGreeter` for the provider trait `Greeter`.
pub fn dyn_trait_ident(provider_trait: &Ident) -> Ident {
    format_ident!("Dyn{}", provider_trait)
}

/// The name of a check trait: `__CheckPerson` for the prefix `__Check` and the context `Person`.
///
/// Precondition: `prefix` is an identifier.
pub fn check_trait_ident(prefix: &str, context: &Ident) -> Ident {
    format_ident!("{}{}", prefix, context)
}

/// The name of the marker struct of a namespace: `__AppNamespaceComponents` for `AppNamespace`.
pub fn namespace_table_ident(namespace: &Ident) -> Ident {
    format_ident!("__{}Components", namespace)
}

/// The name of a record's builder, or of an enum's extractor: `__PartialPerson` for `Person`.
pub fn partial_ident(data_type: &Ident) -> Ident {
    format_ident!("__Partial{}", data_type)
}

/// The name of an enum's extractor by reference: `__PartialRefShape` for `Shape`.
pub fn partial_ref_ident(data_type: &Ident) -> Ident {
    format_ident!("__PartialRef{}", data_type)
}

/// The name of the module inside the module `module` that holds its structs and enums with
/// parameters: `transfers_types` for `transfers`.
pub fn inner_module_ident(module: &Ident) -> Ident {
    format_ident!("{}_types", module)
}

/// The name of a module's private trait: `__TransfersPrivate` for the module trait `Transfers`.
pub fn private_trait_ident(module_trait: &Ident) -> Ident {
    format_ident!("__{}Private", module_trait)
}

/// The name of the walk trait of the method `method`, for the hidden traits named after `prefix`:
/// `__CgpDispatchWalk__{prefix}__{method}`. Every walk's name starts with `__CgpDispatchWalk__`.
pub fn walk_trait_ident(prefix: &Ident, method: &Ident) -> Ident {
    format_ident!("__CgpDispatchWalk__{}__{}", prefix, method)
}

/// The name of the helper trait that reads the associated type `assoc_type` from a variant, for
/// the hidden traits named after `prefix`: `__CgpDispatchType__{prefix}__{assoc_type}`.
pub fn assoc_helper_ident(prefix: &Ident, assoc_type: &Ident) -> Ident {
    format_ident!("__CgpDispatchType__{}__{}", prefix, assoc_type)
}

/// The name of the parameter that stands for the associated type `assoc_type` in the impl of a
/// `#[blanket_trait]`: `__ErrorType__` for `Error`. The ending keeps a type called `Context` apart
/// from the parameter `__Context__`.
pub fn assoc_type_param_ident(assoc_type: &Ident) -> Ident {
    format_ident!("__{}Type__", assoc_type)
}

/// The name of the argument that stands for `self` in a provider's methods: `__context__`, whatever
/// the context type is called, so that no name of the author can clash with it.
pub fn context_value_ident() -> Ident {
    Ident::new("__context__", Span::call_site())
}
