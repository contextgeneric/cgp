//! A module's lifetime and const `#[generics]` parameters reach every module type: the lifetimes
//! first in each declaration and reference, the consts with their types after the context.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use cgp_macro_core::types::cgp_module::{RewriteModuleTypes, context_alias, inner_item};
use syn::visit_mut::VisitMut;
use syn::{Item, ItemFn, ItemType, Type, WherePredicate, parse_quote};

use super::{module_names_with_generics, text};

/// The aliases' imports, grounded on `Context`.
fn currency_specs() -> Vec<UseTypeAttribute> {
    let imports = UseTypeAttributes {
        attributes: vec![syn::parse_str::<UseTypeAttribute>("HasCurrencyType.Currency").unwrap()],
    };
    let context: Type = parse_quote!(Context);
    imports.resolved_specs_for(&context).unwrap()
}

// Concern: `#[generics]` accepted only type parameters, since a lifetime reached an inner item
//   undeclared (`E0261`) and a const was declared as a type, so `[u8; N]` found no value `N`
//   (`E0425`).
// Handled: `ModuleTypeNames` keeps each module generic's kind; `inner_item` declares the module's
//   lifetimes before the type's own and a const as `const N: usize`, and `context_alias` declares
//   them the same way around `Context`.
// Property: by the author's decisions *Lifetime and const module generics* and *Parameter order*,
//   for all module types `X` of a module with `#[generics('a, T, const N: usize = 3)]`, the inner
//   item declares `'a`, `X`'s own lifetimes, its inferred parameters with `N` as a const, then its
//   own type and const parameters; the alias declares `'a`, its own lifetimes, `Context`, `T`,
//   `const N: usize`, then its own parameters, keeping `N`'s default only for a type without own
//   type or const parameters; a reference over `Self` is `X<'a, own lifetimes, Self, T, N, args>`.
// Inputs: a `pub` struct that borrows an abstract type for `'a` and holds `[u8; N]`, a private
//   struct with a lifetime of its own that names the first and `Self`, and a `pub` struct with a
//   type parameter of its own; each type's parameters are the capture rule's, and the expected
//   items are written from the lifetime and const generics design's *Target design*, not from a
//   run of the code.
#[test]
fn lifetimes_lead_and_consts_keep_their_type() {
    let items: Vec<Item> = vec![
        parse_quote! {
            pub struct Tag { pub currency: &'a Currency, pub tag: T, pub codes: [u8; N] }
        },
        parse_quote! { struct Inner<'b> { name: &'b str, tag: Tag, context: PhantomData<Self> } },
        parse_quote! { pub struct Wrapped<V> { pub tag: Tag, pub value: V } },
    ];
    let (types, names) = module_names_with_generics(
        &items,
        &[
            ("Tag", &["Currency", "T", "N"]),
            ("Inner", &["Self", "Currency", "T", "N"]),
            ("Wrapped", &["Currency", "T", "N"]),
        ],
        &["'a", "T", "const N: usize = 3"],
    );

    let inner: Vec<Item> = vec![
        parse_quote! {
            pub struct Tag<'a, Currency, T, const N: usize> {
                pub currency: &'a Currency, pub tag: T, pub codes: [u8; N]
            }
        },
        parse_quote! {
            pub(super) struct Inner<'a, 'b, __Context__, Currency, T, const N: usize> {
                pub(super) name: &'b str,
                pub(super) tag: transfers_types::Tag<'a, Currency, T, N>,
                pub(super) context: PhantomData<__Context__>,
            }
        },
        parse_quote! {
            pub struct Wrapped<'a, Currency, T, const N: usize, V> {
                pub tag: transfers_types::Tag<'a, Currency, T, N>, pub value: V
            }
        },
    ];
    for (item, expected) in types.iter().zip(inner) {
        assert_eq!(
            inner_item(item, &names).map(text),
            Some(text(expected)),
            "the inner item of {}",
            item.ident()
        );
    }

    let aliases: Vec<ItemType> = vec![
        parse_quote! {
            pub type Tag<'a, Context, T, const N: usize = 3> =
                transfers_types::Tag<'a, <Context as HasCurrencyType>::Currency, T, N>;
        },
        parse_quote! {
            #[allow(dead_code)]
            type Inner<'a, 'b, Context, T, const N: usize = 3> =
                transfers_types::Inner<'a, 'b, Context, <Context as HasCurrencyType>::Currency, T, N>;
        },
        parse_quote! {
            pub type Wrapped<'a, Context, T, const N: usize, V> =
                transfers_types::Wrapped<'a, <Context as HasCurrencyType>::Currency, T, N, V>;
        },
    ];
    let specs = currency_specs();
    for (item, expected) in types.iter().zip(aliases) {
        assert_eq!(
            context_alias(item, &specs, &names).map(text),
            Some(text(expected)),
            "the alias of {}",
            item.ident()
        );
    }

    let mut function: ItemFn = parse_quote! {
        fn read(inner: Inner<'b>, wrapped: Wrapped<u8>) -> Tag { todo!() }
    };
    RewriteModuleTypes::in_functions(&names).visit_item_fn_mut(&mut function);
    let expected: ItemFn = parse_quote! {
        fn read(inner: Inner<'a, 'b, Self, T, N>, wrapped: Self::Wrapped<u8>) -> Self::Tag {
            todo!()
        }
    };
    assert_eq!(text(function), text(expected), "the forms in a function");

    let mut written: WherePredicate = parse_quote!(Vec<Tag>: Clone + From<Inner<'static>>);
    RewriteModuleTypes::in_impl_bounds(&names).visit_where_predicate_mut(&mut written);
    let expected: WherePredicate =
        parse_quote!(Vec<Tag<'a, Self, T, N>>: Clone + From<Inner<'a, 'static, Self, T, N>>);
    assert_eq!(text(written), text(expected), "a predicate the user writes");
}

// Property: by the author's decision *Every type of a generic module captures*, extended to
//   lifetimes by *Lifetime and const module generics*, for all module types `X` of a module whose
//   only `#[generics]` parameter is `'a`, `X` takes `'a` whatever it mentions: its inner item
//   declares `'a` first and its alias `X<'a, Context>`.
// Inputs: a struct that names `'a` and `Self`, and a unit struct that names nothing, whose inner
//   item then fails with rustc's `E0392` until the user adds `PhantomData<&'a ()>`; the expected
//   items are written from the property.
#[test]
fn a_lifetime_alone_makes_every_type_capture() {
    let items: Vec<Item> = vec![
        parse_quote! { pub struct Marker(pub PhantomData<(&'a (), Self)>); },
        parse_quote! { pub struct Plain; },
    ];
    let (types, names) =
        module_names_with_generics(&items, &[("Marker", &["Self"]), ("Plain", &[])], &["'a"]);

    let inner: Vec<Item> = vec![
        parse_quote! {
            pub struct Marker<'a, __Context__>(pub PhantomData<(&'a (), __Context__)>);
        },
        parse_quote! {
            pub struct Plain<'a>;
        },
    ];
    let aliases: Vec<ItemType> = vec![
        parse_quote! { pub type Marker<'a, Context> = transfers_types::Marker<'a, Context>; },
        parse_quote! { pub type Plain<'a, Context> = transfers_types::Plain<'a>; },
    ];
    let specs = currency_specs();
    for ((item, inner), alias) in types.iter().zip(inner).zip(aliases) {
        assert_eq!(
            inner_item(item, &names).map(text),
            Some(text(inner)),
            "the inner item of {}",
            item.ident()
        );
        assert_eq!(
            context_alias(item, &specs, &names).map(text),
            Some(text(alias)),
            "the alias of {}",
            item.ident()
        );
    }
}
