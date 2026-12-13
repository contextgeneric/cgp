//! `Self` in a module type's body names the context: the hidden item takes it as `__Context__`,
//! the alias passes `Context` for it, and a type that reaches it through another type takes it too.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use cgp_macro_core::types::cgp_module::{context_alias, hidden_item};
use syn::{Item, ItemType, Type, parse_quote};

use super::{module_names_with_generics, text};

// Property: for all module types `X` whose parameters hold `Self`, `hidden_item` emits `__X` with
//   `__Context__` among its parameters and every bare `Self` in its body as `__Context__`, a field
//   of another such type `Y` as `__Y<__Context__, ...>`, and `context_alias` emits
//   `X<Context, G> = __X<Context, ...>`; a `#[generics]` default stays on the alias's parameter
//   unless the type has its own type parameters, after which Rust rejects a defaulted one.
// The rule is the author's decision that `Self` in a module type's field stands for the context,
//   which the user writes and the macro maps.
// Inputs: a struct that names `Self` directly, a struct that reaches it only through the first, and
//   a struct with its own type parameter, in a module with `#[generics(T = u8)]`; the parameters
//   are the capture rule's, and the expected items are written from the module-generics design's
//   expansion, not from a run of the code.
#[test]
fn self_becomes_the_context_parameter() {
    let items: Vec<Item> = vec![
        parse_quote! { pub struct Wrapper { pub inner: T, pub context: PhantomData<Self> } },
        parse_quote! { pub struct Outer { pub wrapper: Wrapper } },
        parse_quote! { pub struct Tagged<V> { pub value: V, pub wrapper: Wrapper } },
    ];
    let (types, names) = module_names_with_generics(
        &items,
        &[
            ("Wrapper", &["Self", "T"]),
            ("Outer", &["Self", "T"]),
            ("Tagged", &["Self", "T"]),
        ],
        &["T"],
    );
    let names = names.with_module_generic_defaults([(super::ident("T"), parse_quote!(u8))].into());

    let hidden: Vec<Item> = vec![
        parse_quote! {
            #[doc(hidden)]
            pub struct __Wrapper<__Context__, T> { pub inner: T, pub context: PhantomData<__Context__> }
        },
        parse_quote! {
            #[doc(hidden)]
            pub struct __Outer<__Context__, T> { pub wrapper: __Wrapper<__Context__, T> }
        },
        parse_quote! {
            #[doc(hidden)]
            pub struct __Tagged<__Context__, T, V> { pub value: V, pub wrapper: __Wrapper<__Context__, T> }
        },
    ];
    for (item, expected) in types.iter().zip(hidden) {
        assert_eq!(
            hidden_item(item, &names).map(text),
            Some(text(expected)),
            "the hidden item of {}",
            item.ident()
        );
    }

    let specs = UseTypeAttributes {
        attributes: Vec::<UseTypeAttribute>::new(),
    }
    .resolved_specs_for(&parse_quote!(Context) as &Type)
    .unwrap();
    let aliases: Vec<ItemType> = vec![
        parse_quote! { pub type Wrapper<Context, T = u8> = __Wrapper<Context, T>; },
        parse_quote! { pub type Outer<Context, T = u8> = __Outer<Context, T>; },
        parse_quote! { pub type Tagged<Context, T, V> = __Tagged<Context, T, V>; },
    ];
    for (item, expected) in types.iter().zip(aliases) {
        assert_eq!(
            context_alias(item, &specs, &names).map(text),
            Some(text(expected)),
            "the alias of {}",
            item.ident()
        );
    }
}
