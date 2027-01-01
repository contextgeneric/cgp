//! The items that `#[derive_dispatch]` generates for a component that dispatches on an argument,
//! checked against `to_component_dispatch_items`'s postcondition through the real
//! `#[cgp_component]` expansion.

use quote::{ToTokens, quote};
use syn::{File, Item, ItemImpl, Visibility};

/// Expands a `#[derive_dispatch]` component with an associated type and two methods.
fn expand() -> File {
    let tokens = cgp_macro_lib::cgp_component(
        quote!(Summarizer),
        quote! {
            #[derive_dispatch]
            pub trait CanSummarize<T> {
                type Summary;

                fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;

                fn weight(&self, scale: u32, #[dispatch] value: T) -> u32;
            }
        },
    )
    .unwrap();

    syn::parse2(tokens).unwrap()
}

/// The last segment of the trait an impl implements, and its `Self` type as text.
fn impl_parts(item_impl: &ItemImpl) -> Option<(String, String)> {
    let (_, path, _) = item_impl.trait_.as_ref()?;
    let trait_ident = path.segments.last()?.ident.to_string();
    let self_ty = item_impl.self_ty.to_token_stream().to_string();
    Some((trait_ident, self_ty))
}

// Property: the postcondition of `to_component_dispatch_items`: one helper trait per associated
//   type, then one walk trait per method in the trait's order, each public and `#[doc(hidden)]`;
//   each helper has an `Either` impl and no `Void` impl; each walk has one `Either` impl and one
//   `Void` impl; and the provider trait has one impl for `UseDispatch`.
// Inputs: a trait with an associated type and two methods of different forms, so the order of
//   helpers and walks and the per-method items are each observable.
#[test]
fn generates_one_helper_per_associated_type_and_one_walk_per_method() {
    let file = expand();

    let hidden_traits: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Trait(item_trait)
                if item_trait.ident.to_string().starts_with("__CgpDispatch") =>
            {
                assert!(
                    matches!(item_trait.vis, Visibility::Public(_)),
                    "`{}` takes the provider trait's visibility",
                    item_trait.ident
                );
                assert!(
                    item_trait
                        .attrs
                        .iter()
                        .any(|attr| attr.to_token_stream().to_string() == "# [doc (hidden)]"),
                    "`{}` is hidden from the docs",
                    item_trait.ident
                );
                Some(item_trait.ident.to_string())
            }
            _ => None,
        })
        .collect();

    assert_eq!(
        hidden_traits,
        [
            "__CgpDispatchType__Summarizer__Summary",
            "__CgpDispatchWalk__Summarizer__summarize",
            "__CgpDispatchWalk__Summarizer__weight",
        ]
    );

    let impls: Vec<(String, String)> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item_impl) => impl_parts(item_impl),
            _ => None,
        })
        .collect();

    let count = |trait_ident: &str, self_prefix: &str| {
        impls
            .iter()
            .filter(|(ident, self_ty)| ident == trait_ident && self_ty.contains(self_prefix))
            .count()
    };

    assert_eq!(count("__CgpDispatchType__Summarizer__Summary", "Either"), 1);
    assert_eq!(count("__CgpDispatchType__Summarizer__Summary", "Void"), 0);

    for walk in [
        "__CgpDispatchWalk__Summarizer__summarize",
        "__CgpDispatchWalk__Summarizer__weight",
    ] {
        assert_eq!(count(walk, "Either"), 1, "the `Either` impls of `{walk}`");
        assert_eq!(count(walk, "Void"), 1, "the `Void` impls of `{walk}`");
    }

    assert_eq!(
        count("Summarizer", "UseDispatch"),
        1,
        "the `UseDispatch` impl"
    );
}
