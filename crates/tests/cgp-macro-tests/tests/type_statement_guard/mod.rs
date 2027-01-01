//! The guard that a `type Key = Type;` statement puts on each entry that it gives, over each kind
//! of key.
//!
//! A program with a right key compiles without the guard too, so these tests read the guard itself.
//! The snapshots in `cgp-tests` pin the impl that it stands on.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/delegate_components.md.

use cgp_macro_core::types::delegate_component::{EvalDelegateEntries, TypeDelegateStatement};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{parse_quote, parse2};

/// Asserts that the statement `type #key = T;` gives one entry for each of `components`, in their
/// order, and that the guard of each entry asks whether that component is the key of an abstract
/// type.
#[track_caller]
fn check_guards(key: TokenStream, components: &[TokenStream]) {
    let statement: TypeDelegateStatement = parse2(quote!(type #key = T;)).unwrap();
    let entries = statement.eval_entries(&parse_quote!(App)).unwrap();

    let guards: Vec<String> = entries
        .iter()
        .map(|entry| entry.guard.to_token_stream().to_string())
        .collect();
    let expected: Vec<String> = components
        .iter()
        .map(|component| {
            quote!(::cgp::macro_prelude::TypeKey<#component>: ::core::marker::Sized).to_string()
        })
        .collect();

    assert_eq!(guards, expected, "the guards of `type {key} = T;`");
}

// Property: for a key without a path, the guard asks the key itself, with its arguments.
// Inputs: a name, a path through a module, an argument, and a parameter.
#[test]
fn a_plain_key_is_asked_itself() {
    check_guards(quote!(Label), &[quote!(Label)]);
    check_guards(
        quote!(label_type_provider::Label),
        &[quote!(label_type_provider::Label)],
    );
    check_guards(quote!(Value<NameTag>), &[quote!(Value<NameTag>)]);
    check_guards(quote!(<Tag> Value<Tag>), &[quote!(Value<Tag>)]);
}

// Property: each key of a list has a guard of its own, which asks that key.
// Concern: one guard for the whole list would let a wrong key beside a right one compile.
// Handled: each evaluated key names its own component, and the statement guards each of them.
#[test]
fn each_key_of_a_list_is_asked() {
    check_guards(
        quote!([Width, <Tag> Value<Tag>, height::Height]),
        &[quote!(Width), quote!(Value<Tag>), quote!(height::Height)],
    );
}

// Property: for an `@`-path, the guard asks the first segment that is a type. The names in front of
//   it lead to the component, and the segments behind it are arguments of its trait.
// Inputs: a key at the end, one with arguments behind it, and one at the start, as under `open`.
#[test]
fn the_first_type_of_a_path_is_asked() {
    check_guards(quote!(@app.size.Depth), &[quote!(Depth)]);
    check_guards(quote!(@app.Label.u32.Meters), &[quote!(Label)]);
    check_guards(quote!(@Label.<T> Vec<T>), &[quote!(Label)]);
}

// Property: each path that a group stands for has a guard of its own, which asks the first type of
//   that path.
// Inputs: a group of keys, with a longer path in it, and a group of arguments behind one key.
#[test]
fn each_path_of_a_group_is_asked() {
    check_guards(
        quote!(@app.{Width, size.Depth.u8}),
        &[quote!(Width), quote!(Depth)],
    );
    check_guards(
        quote!(@app.[Width, Height].u8),
        &[quote!(Width), quote!(Height)],
    );
    check_guards(quote!(@Label.{u16, u32}), &[quote!(Label), quote!(Label)]);
}
