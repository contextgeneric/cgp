//! What each walk lifetime case produces in the real `#[cgp_component]` expansion, under each
//! target: the lifetimes the walk trait takes, and the bound with which the `UseDispatch` impl
//! requires the walk. The `dispatch_walk` target's `walk_lifetimes.rs` checks which case each
//! marked input takes over its whole domain, so this file samples each case once per target. The
//! expected expansion comes from the walk's lifetime rules in
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md, *Behavior and corner
//! cases*.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{File, Item, ItemImpl};

/// How the `UseDispatch` impl requires a walk.
#[derive(Debug)]
enum UseBound {
    /// An owned form: the walk over the extractor, without a lifetime.
    Plain,
    /// A quantified walk: `for<'__a__>` over the extractor.
    Quantified,
    /// A walk fixed at this lifetime: the dispatched type outlives it, without `for<'__a__>`.
    Fixed(&'static str),
}

/// One case: a trait whose single method `m` marks one input, the dispatched type's name in the
/// `UseDispatch` impl, the walk trait's expected lifetime parameters, and its expected bound.
struct Case {
    name: &'static str,
    item: TokenStream,
    param: &'static str,
    walk_lifetimes: &'static [&'static str],
    use_bound: UseBound,
}

fn expand(item: TokenStream) -> File {
    let tokens = cgp_macro_lib::cgp_component(quote!(Caller), item.clone())
        .unwrap_or_else(|error| panic!("`{item}` was rejected: {error}"));
    syn::parse2(tokens).unwrap()
}

fn use_dispatch_impl(file: &File) -> &ItemImpl {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Impl(item_impl)
                if item_impl.trait_.as_ref().is_some_and(|(_, path, _)| {
                    path.segments.last().is_some_and(|s| s.ident == "Caller")
                }) && item_impl
                    .self_ty
                    .to_token_stream()
                    .to_string()
                    .contains("UseDispatch") =>
            {
                Some(item_impl)
            }
            _ => None,
        })
        .expect("the expansion holds the `UseDispatch` impl")
}

fn check_case(case: &Case) {
    let file = expand(case.item.clone());
    let name = case.name;

    let walk = file
        .items
        .iter()
        .find_map(|item| match item {
            Item::Trait(item_trait) if item_trait.ident == "__CgpDispatchWalk__Caller__m" => {
                Some(item_trait)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{name}: the expansion defines the walk of `m`"));

    let lifetimes: Vec<String> = walk
        .generics
        .lifetimes()
        .map(|param| param.lifetime.to_string())
        .collect();
    assert_eq!(
        lifetimes, case.walk_lifetimes,
        "{name}: the walk trait's lifetime parameters"
    );

    let bounds = use_dispatch_impl(&file)
        .generics
        .where_clause
        .to_token_stream()
        .to_string();
    let quantified = bounds.contains("for < '__a__ >");

    match &case.use_bound {
        UseBound::Plain | UseBound::Fixed(_) => assert!(
            !quantified,
            "{name}: `UseDispatch` quantifies no lifetime: {bounds}"
        ),
        UseBound::Quantified => assert!(
            quantified,
            "{name}: `UseDispatch` bounds the walk `for<'__a__>`: {bounds}"
        ),
    }

    match &case.use_bound {
        UseBound::Fixed(lifetime) => {
            let outlives = format!("{} : {lifetime}", case.param);
            assert!(
                bounds.contains(&outlives),
                "{name}: `UseDispatch` requires `{outlives}`: {bounds}"
            );
        }
        UseBound::Plain | UseBound::Quantified => {
            let outlives = format!("{} : '", case.param);
            assert!(
                !bounds.contains(&outlives),
                "{name}: `UseDispatch` bounds `{}` by no lifetime: {bounds}",
                case.param
            );
        }
    }
}

// Property: for every walk lifetime case, the expansion's walk trait and `UseDispatch` impl take
//   the case's lifetimes: an owned walk takes none; a walk fixed at a lifetime keeps it, with the
//   dispatched type outliving it; a quantified walk takes `'__a__` as a parameter, unless it is
//   lifetime-free, and `UseDispatch` bounds it `for<'__a__>`; only a fixed walk bounds the
//   dispatched type by a lifetime.
// Relies on: classify_walk_lifetime's postcondition and the `dispatch_walk` target's test of it.
// Inputs: each case under both targets, the fixed case at a trait lifetime and at `'static`,
//   whose walk parameters differ, each named in the failure message.
#[test]
fn each_walk_lifetime_case_produces_its_lifetimes_in_the_expansion() {
    let cases = [
        Case {
            name: "receiver, owned",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m(#[dispatch] self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Plain,
        },
        Case {
            name: "receiver, `&`, elided",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m(#[dispatch] &self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, `&`, trait lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<'t> { fn m(#[dispatch] &'t self) -> &'t str; }
            },
            param: "__Context__",
            walk_lifetimes: &["'t"],
            use_bound: UseBound::Fixed("'t"),
        },
        Case {
            name: "receiver, `&`, `'static`",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m(#[dispatch] &'static self) -> &'static str; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Fixed("'static"),
        },
        Case {
            name: "receiver, async `&`, lifetime only in the receiver",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m(#[dispatch] &self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "argument, owned",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m(&self, #[dispatch] value: T) -> u8; }
            },
            param: "T",
            walk_lifetimes: &[],
            use_bound: UseBound::Plain,
        },
        Case {
            name: "argument, `&`, elided",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m(&self, #[dispatch] value: &T) -> u8; }
            },
            param: "T",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "argument, `&`, trait lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<'t, T> { fn m(&self, #[dispatch] value: &'t T) -> &'t str; }
            },
            param: "T",
            walk_lifetimes: &["'t"],
            use_bound: UseBound::Fixed("'t"),
        },
        Case {
            name: "argument, `&`, `'static`",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m(&self, #[dispatch] value: &'static T) -> &'static str; }
            },
            param: "T",
            walk_lifetimes: &[],
            use_bound: UseBound::Fixed("'static"),
        },
        Case {
            name: "argument, async `&`, lifetime only in the argument",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { async fn m(&self, #[dispatch] value: &T) -> u8; }
            },
            param: "T",
            walk_lifetimes: &[],
            use_bound: UseBound::Quantified,
        },
    ];

    for case in &cases {
        check_case(case);
    }
}
