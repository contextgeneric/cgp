use proc_macro2::Span;
use syn::Ident;

/// The name of an item made from a function, a module, or a method: `name` in PascalCase, with the
/// span of `name`. So `fn rectangle_area` gives the trait `RectangleArea`.
pub fn pascal_case_ident(name: &Ident) -> Ident {
    let pascal_case: String = name
        .to_string()
        .split('_')
        .filter(|word| !word.is_empty())
        .flat_map(|word| {
            word.chars()
                .enumerate()
                .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
        })
        .collect();

    Ident::new(&pascal_case, name.span())
}

/// The name of a component's key: `GreeterComponent` for the provider trait `Greeter`.
pub fn component_ident(provider_trait: &Ident) -> Ident {
    affixed_ident("", provider_trait, "Component")
}

/// The name of an abstract type's provider trait: `NameTypeProvider` for the type `Name`.
pub fn type_provider_ident(assoc_type: &Ident) -> Ident {
    affixed_ident("", assoc_type, "TypeProvider")
}

/// The name of a getter's provider trait: `NameGetter` for the trait `HasName`, and `None` for a
/// trait whose name is not `Has` and a name.
pub fn getter_provider_ident(consumer_trait: &Ident) -> Option<Ident> {
    let name = consumer_trait.to_string();
    let field = name.strip_prefix("Has").filter(|field| !field.is_empty())?;

    Some(Ident::new(&format!("{field}Getter"), consumer_trait.span()))
}

/// The name of a component's dyn-compatible trait: `DynGreeter` for the provider trait `Greeter`.
pub fn dyn_trait_ident(provider_trait: &Ident) -> Ident {
    affixed_ident("Dyn", provider_trait, "")
}

/// The name of a check trait: `__CheckPerson` for the prefix `__Check` and the context `Person`.
///
/// Precondition: `prefix` is an identifier.
pub fn check_trait_ident(prefix: &str, context: &Ident) -> Ident {
    affixed_ident(prefix, context, "")
}

/// The name of the marker struct of a namespace: `__AppNamespaceComponents` for `AppNamespace`.
pub fn namespace_table_ident(namespace: &Ident) -> Ident {
    affixed_ident("__", namespace, "Components")
}

/// The name of a record's builder, or of an enum's extractor: `__PartialPerson` for `Person`.
pub fn partial_ident(data_type: &Ident) -> Ident {
    affixed_ident("__Partial", data_type, "")
}

/// The name of an enum's extractor by reference: `__PartialRefShape` for `Shape`.
pub fn partial_ref_ident(data_type: &Ident) -> Ident {
    affixed_ident("__PartialRef", data_type, "")
}

/// The name of the hidden item of a module's type: `__Amount` for `Amount`.
pub fn hidden_type_ident(module_type: &Ident) -> Ident {
    affixed_ident("__", module_type, "")
}

/// The name of a module's private trait: `__TransfersPrivate` for the module trait `Transfers`.
pub fn private_trait_ident(module_trait: &Ident) -> Ident {
    affixed_ident("__", module_trait, "Private")
}

/// The name of the walk trait of the method `method`, for the hidden traits named after `prefix`:
/// `__CgpDispatchWalk__{prefix}__{method}`. Every walk's name starts with `__CgpDispatchWalk__`.
pub fn walk_trait_ident(prefix: &Ident, method: &Ident) -> Ident {
    quote::format_ident!("__CgpDispatchWalk__{}__{}", prefix, method)
}

/// The name of the helper trait that reads the associated type `assoc_type` from a variant, for
/// the hidden traits named after `prefix`: `__CgpDispatchType__{prefix}__{assoc_type}`.
pub fn assoc_helper_ident(prefix: &Ident, assoc_type: &Ident) -> Ident {
    quote::format_ident!("__CgpDispatchType__{}__{}", prefix, assoc_type)
}

/// The name of the context argument in a provider trait's methods: `__context__` for
/// `__Context__`, and `__app__` for `App`. A name that starts with an underscore gets no others.
pub fn context_value_ident(context: &Ident) -> Ident {
    let name = context.to_string();
    let mut snake_case = String::new();
    let mut previous = '_';

    for ch in name.chars() {
        if ch.is_uppercase() && previous != '_' {
            snake_case.push('_');
        }
        snake_case.push(ch);
        previous = ch;
    }

    let snake_case = snake_case.to_lowercase();

    if name.starts_with('_') {
        Ident::new(&snake_case, Span::call_site())
    } else {
        Ident::new(&format!("__{snake_case}__"), Span::call_site())
    }
}

fn affixed_ident(prefix: &str, ident: &Ident, suffix: &str) -> Ident {
    Ident::new(&format!("{prefix}{ident}{suffix}"), ident.span())
}
