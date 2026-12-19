//! The items `select_items` keeps: those whose names start with a prefix, and the impls whose
//! trait or self type does, in the expansion's order.

use cgp_macro_test_util_lib::functions::{pretty_format_view, select_items};
use quote::{ToTokens, quote};
use syn::{File, Item, Type};

/// Each item as `trait X`, `struct X`, `use`, or `impl T for S` with the last segments of `T` and
/// `S`, so a test compares the kept items with a list written by hand.
fn describe(file: &File) -> Vec<String> {
    file.items
        .iter()
        .map(|item| match item {
            Item::Trait(item) => format!("trait {}", item.ident),
            Item::Struct(item) => format!("struct {}", item.ident),
            Item::Fn(item) => format!("fn {}", item.sig.ident),
            Item::Use(_) => "use".to_owned(),
            Item::Impl(item) => {
                let trait_name = item
                    .trait_
                    .as_ref()
                    .and_then(|(_, path, _)| path.segments.last())
                    .map(|segment| segment.ident.to_string())
                    .unwrap_or_default();
                let self_name = match &*item.self_ty {
                    Type::Path(type_path) => {
                        type_path.path.segments.last().unwrap().ident.to_string()
                    }
                    other => other.to_token_stream().to_string(),
                };
                format!("impl {trait_name} for {self_name}")
            }
            other => panic!("unexpected item {}", other.to_token_stream()),
        })
        .collect()
}

/// An expansion of every kind the view meets: a walk and a helper trait with their impls, the
/// `UseDispatch` impl and its `IsProviderFor` impl, an impl whose only selected part is its self
/// type, and the component's other items, which a dispatch view leaves out.
fn expansion() -> File {
    syn::parse2(quote! {
        use core::marker::PhantomData;
        pub trait CanEncode<T> { fn encode(&self, value: &T) -> u8; }
        impl<C, T> CanEncode<T> for C where C: Encoder<C, T> {
            fn encode(&self, value: &T) -> u8 { C::encode(self, value) }
        }
        pub struct EncoderComponent;
        pub trait __CgpDispatchType__Encoder__Summary<I> { type Summary; }
        impl<I, Tag, V, R> __CgpDispatchType__Encoder__Summary<I> for Either<Field<Tag, V>, R> { type Summary = u8; }
        pub trait __CgpDispatchWalk__Encoder__encode<I, E> { fn dispatch(e: E) -> u8; }
        impl<I, E, Tag, V, R> __CgpDispatchWalk__Encoder__encode<I, E> for Either<Field<Tag, V>, R> {
            fn dispatch(e: E) -> u8 { 0 }
        }
        impl<I, E> __CgpDispatchWalk__Encoder__encode<I, E> for Void { fn dispatch(e: E) -> u8 { 0 } }
        impl Clone for __CgpDispatchMarker { fn clone(&self) -> Self { todo!() } }
        impl<C, T, I> Encoder<C, T> for ::cgp::macro_prelude::UseDispatch<I> {
            fn encode(context: &C, value: &T) -> u8 { 0 }
        }
        impl<C, T, I> IsProviderFor<EncoderComponent, C, (T,)> for UseDispatch<I> {}
        impl<C, T> Encoder<C, T> for UseContext { fn encode(context: &C, value: &T) -> u8 { 0 } }
        fn __helper__() {}
    })
    .unwrap()
}

// Property: the postcondition of `select_items`: the kept items are exactly those whose own name
//   starts with a prefix and the impls whose trait or self type does, in the expansion's order.
// Inputs: a dispatch view, `["__CgpDispatch", "UseDispatch"]`, over an expansion with an item of
//   each kind: the selected traits and their impls, an impl selected by its self type alone, an
//   impl selected by its self type under a path, and the unselected trait, struct, `use`, impls,
//   and function, including a trait impl for an unselected self type.
#[test]
fn keeps_the_named_items_and_their_impls_in_order() {
    let prefixes = ["__CgpDispatch".to_owned(), "UseDispatch".to_owned()];
    let view = select_items(expansion(), &prefixes);

    assert_eq!(
        describe(&view),
        [
            "trait __CgpDispatchType__Encoder__Summary",
            "impl __CgpDispatchType__Encoder__Summary for Either",
            "trait __CgpDispatchWalk__Encoder__encode",
            "impl __CgpDispatchWalk__Encoder__encode for Either",
            "impl __CgpDispatchWalk__Encoder__encode for Void",
            "impl Clone for __CgpDispatchMarker",
            "impl Encoder for UseDispatch",
            "impl IsProviderFor for UseDispatch",
        ]
    );
}

// Property: under `select_items`'s postcondition, a view without prefixes selects no item, and a
//   view whose prefix no name starts with selects none either.
// Inputs: the empty list and a prefix that only an item's body mentions, `encode`, which names a
//   method but no item.
#[test]
fn keeps_nothing_without_a_matching_prefix() {
    assert!(select_items(expansion(), &[]).items.is_empty());
    assert!(
        select_items(expansion(), &["encode".to_owned()])
            .items
            .is_empty()
    );
}

// Property: `pretty_format_view` formats exactly the items `select_items` keeps, from the
//   expansion with its macro prelude stripped.
// Inputs: the real `#[cgp_component]` expansion of a `#[derive_dispatch]` component, whose paths
//   name `::cgp::macro_prelude`, under the view of its walk and `UseDispatch`.
#[test]
fn formats_the_selected_items_of_a_real_expansion() {
    let tokens = cgp_macro_lib::cgp_component(
        quote!(Caller),
        quote! {
            #[derive_dispatch]
            pub trait CanCall { fn call(#[dispatch] &self) -> u8; }
        },
    )
    .unwrap();

    let view = pretty_format_view(
        tokens,
        &["__CgpDispatch".to_owned(), "UseDispatch".to_owned()],
    )
    .unwrap();

    assert!(
        view.contains("pub trait __CgpDispatchWalk__Caller__call"),
        "{view}"
    );
    assert!(view.contains("for UseDispatch<__Inner__>"), "{view}");
    assert!(!view.contains("pub trait CanCall"), "{view}");
    assert!(!view.contains("pub struct CallerComponent"), "{view}");
    assert!(!view.contains("macro_prelude"), "{view}");
}
