//! `DispatchSpec::for_plain_trait` and `to_plain_trait_dispatch` on a plain trait, checked
//! against their postconditions: the specification the walk reads, the walks whose `Either`
//! impls call each payload's own impl, and the blanket impl that starts them.

use cgp_macro_core::types::cgp_auto_dispatch::to_plain_trait_dispatch;
use cgp_macro_core::types::dispatch::{DispatchCallee, DispatchSpec, receiver_records};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{ImplItem, Item, ItemImpl};

use super::parse_trait;

/// The tokens as text, without the `::cgp::macro_prelude::` that qualifies each CGP item.
fn text(tokens: impl ToTokens) -> String {
    tokens
        .to_token_stream()
        .to_string()
        .replace(":: cgp :: macro_prelude :: ", "")
}

fn has_unit() -> TokenStream {
    quote! {
        pub trait HasUnit<T>: Clone {
            type Unit: Copy;
            fn unit(&self, scale: T) -> Self::Unit;
            fn reset(&mut self);
            fn into_unit(self) -> Self::Unit;
        }
    }
}

// Property: the postcondition of `DispatchSpec::for_plain_trait`: the trait's name and
//   visibility, `__Variants__` as the dispatched parameter, the trait's own generics, the
//   `OwnTrait` callee, the trait's own associated types with their bounds, no projections, and
//   each method's own signature with the receiver as its marked input at index 0.
// Inputs: a generic trait with a supertrait, a bounded associated type, and the three receiver
//   forms, one with an argument.
#[test]
fn the_specification_reads_the_trait_itself() {
    let item_trait = parse_trait(has_unit());
    let records = receiver_records(&item_trait).unwrap();
    let spec = DispatchSpec::for_plain_trait(&item_trait, &records).unwrap();

    assert_eq!(
        spec.prefix(),
        "HasUnit",
        "the hidden traits take the trait's name"
    );
    assert_eq!(text(spec.vis()), "pub", "and its visibility");
    assert_eq!(
        spec.param(),
        "__Variants__",
        "the walk dispatches on the enum's parameter"
    );
    assert_eq!(
        text(spec.generics()),
        text(&item_trait.generics),
        "the trait's own generics"
    );
    assert_eq!(
        spec.callee(),
        &DispatchCallee::OwnTrait,
        "a variant calls its payload's impl"
    );
    assert_eq!(
        spec.associated_types()
            .iter()
            .map(|assoc_type| (assoc_type.ident.to_string(), text(&assoc_type.bounds)))
            .collect::<Vec<_>>(),
        [("Unit".to_owned(), "Copy".to_owned())],
        "the trait's own associated type, with its bounds",
    );
    assert!(
        spec.projections().is_empty(),
        "a plain trait has no projections"
    );

    let methods = item_trait.items.iter().filter_map(|item| match item {
        syn::TraitItem::Fn(method) => Some(method),
        _ => None,
    });

    for (entry, method) in spec.methods().iter().zip(methods) {
        assert_eq!(
            entry.marked_index(),
            0,
            "`{}` dispatches on its receiver",
            entry.ident()
        );
        assert_eq!(
            text(entry.signature()),
            text(&method.sig),
            "`{}` keeps the trait's own signature",
            entry.ident()
        );
    }
}

fn impls_of<'a>(items: &'a [Item], trait_ident: &str) -> Vec<&'a ItemImpl> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item_impl)
                if item_impl
                    .trait_
                    .as_ref()
                    .is_some_and(|(_, path, _)| path.segments[0].ident == trait_ident) =>
            {
                Some(item_impl)
            }
            _ => None,
        })
        .collect()
}

// Property: the postcondition of `to_plain_trait_dispatch` for the walks: one helper per
//   associated type and one walk per method, named after the trait, whose `Either` impl bounds
//   the payload by the trait itself, with the associated type's parameter, and calls the
//   payload's own method; no walk names an inner provider.
// Inputs: the trait of the specification's test, whose three methods take the three forms.
#[test]
fn each_walk_calls_the_payloads_own_impl() {
    let (items, _) = to_plain_trait_dispatch(&parse_trait(has_unit())).unwrap();

    let names: Vec<String> = items
        .iter()
        .filter_map(|item| match item {
            Item::Trait(item_trait) => Some(item_trait.ident.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        [
            "__CgpDispatchType__HasUnit__Unit",
            "__CgpDispatchWalk__HasUnit__unit",
            "__CgpDispatchWalk__HasUnit__reset",
            "__CgpDispatchWalk__HasUnit__into_unit",
        ],
        "one helper, then one walk per method, in order",
    );

    for method in ["unit", "reset", "into_unit"] {
        let walk = format!("__CgpDispatchWalk__HasUnit__{method}");
        let either = impls_of(&items, &walk)
            .into_iter()
            .find(|item_impl| text(&item_impl.self_ty).starts_with("Either"))
            .unwrap_or_else(|| panic!("`{walk}` has an `Either` impl"));
        let either_text = text(either);

        assert!(
            either_text.contains(&text(quote!(__Value__: HasUnit<T, Unit = __Unit__>))),
            "`{walk}`'s `Either` impl bounds the payload by the trait: {either_text}"
        );
        assert!(
            either_text.contains(&format!("< __Value__ as HasUnit < T > > :: {method}")),
            "`{walk}` calls the payload's own `{method}`: {either_text}"
        );
    }

    let all = items.iter().map(text).collect::<String>();
    assert!(
        !all.contains("__Inner__"),
        "no item names an inner provider: {all}"
    );
}

// Property: the postcondition of `to_blanket_impl`: `impl<__Variants__, …> Trait<…> for
//   __Variants__` with the trait's own parameters, the entry's predicates, the supertraits as a
//   bound on `__Variants__`, the associated type set to its parameter, and each method with the
//   trait's own signature, which hands its receiver's extractor to the walk.
// Inputs: the trait of the specification's test, whose supertrait `Clone` and three receiver
//   forms reach every part of the header and each extractor.
#[test]
fn the_blanket_impl_starts_each_walk_from_its_receiver() {
    let (_, blanket_impl) = to_plain_trait_dispatch(&parse_trait(has_unit())).unwrap();

    assert_eq!(
        text(&blanket_impl.generics.params),
        "__Variants__ , T , __Unit__",
        "the enum's parameter, the trait's, and the associated type's"
    );
    assert_eq!(
        text(&blanket_impl.trait_.as_ref().unwrap().1),
        "HasUnit < T >",
        "the trait with its own parameters"
    );
    assert_eq!(
        text(&blanket_impl.self_ty),
        "__Variants__",
        "for every enum"
    );

    let predicates = text(&blanket_impl.generics.where_clause);
    for predicate in [
        quote!(__Variants__: HasFields + HasExtractorRef + HasExtractorMut + HasExtractor),
        quote!(<__Variants__ as HasFields>::Fields: __CgpDispatchType__HasUnit__Unit<T, Unit = __Unit__>),
        quote!(__Unit__: Copy),
        quote!(__Variants__: Clone),
    ] {
        assert!(
            predicates.contains(&text(&predicate)),
            "the impl requires `{predicate}`: {predicates}"
        );
    }

    let mut methods = Vec::new();
    for item in &blanket_impl.items {
        match item {
            ImplItem::Type(assoc) => assert_eq!(text(assoc), "type Unit = __Unit__ ;"),
            ImplItem::Fn(method) => methods.push(method),
            other => panic!("unexpected item `{}`", text(other)),
        }
    }

    let expected = [
        (
            "fn unit (& self , __arg_1__ : T) -> Self :: Unit",
            "HasExtractorRef :: extractor_ref (self)",
        ),
        (
            "fn reset (& mut self)",
            "HasExtractorMut :: extractor_mut (self)",
        ),
        (
            "fn into_unit (self) -> Self :: Unit",
            "HasExtractor :: to_extractor (self)",
        ),
    ];
    assert_eq!(
        methods.len(),
        expected.len(),
        "one method per method of the trait"
    );

    for (method, (signature, extractor)) in methods.iter().zip(expected) {
        assert_eq!(
            text(&method.sig),
            signature,
            "the trait's own signature, rebound by position"
        );
        assert!(
            text(&method.block).contains(extractor),
            "`{signature}` hands `{extractor}` to its walk: {}",
            text(&method.block)
        );
    }
}

// Property: `DispatchSpec::for_plain_trait` replaces each `Self` in the trait's `where` clause,
//   alone or as a path's first segment and at any depth, with `__Variants__`, and leaves the rest
//   of the generics as the trait writes them.
// Inputs: `Self` as a bounded type and inside another predicate's bound, beside a predicate
//   that names no `Self`.
#[test]
fn the_specification_bounds_the_enum_by_the_traits_where_self() {
    let item_trait = parse_trait(quote! {
        pub trait HasUnit<T>
        where
            Self: Clone,
            T: From<Self>,
            T: Copy,
        {
            type Unit;
            fn unit(&self, scale: T) -> Self::Unit;
        }
    });
    let records = receiver_records(&item_trait).unwrap();
    let spec = DispatchSpec::for_plain_trait(&item_trait, &records).unwrap();

    assert_eq!(
        text(&spec.generics().where_clause),
        text(quote! {
            where
                __Variants__: Clone,
                T: From<__Variants__>,
                T: Copy,
        }),
        "each `Self` in the `where` clause names the enum",
    );
}
