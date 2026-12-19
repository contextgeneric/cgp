//! The walk's lifetime case for each form, lifetime kind, and target, checked through the real
//! `#[cgp_component]` expansion: the lifetimes the walk trait takes, and the bound with which the
//! `UseDispatch` impl requires the walk. The expected cases come from the walk's lifetime rules in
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
            Item::Trait(item_trait) if item_trait.ident == "__Caller__method__m" => {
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

// Property: for every marked input, the walk's lifetime case follows its form and its lifetime:
//   an owned form takes no lifetime; a borrow that names a lifetime the method does not declare,
//   a trait lifetime or `'static`, is fixed at it, with the dispatched type outliving it; any other
//   borrow is quantified at `'__a__`, which the walk takes as a parameter unless the method is
//   async and its signature names `'__a__` only in the marked input; only a fixed walk bounds the
//   dispatched type by a lifetime.
// Inputs: the small domain of form (owned, `&`, `&mut`), lifetime kind (elided, method, trait,
//   `'static`), asynchrony, and a lifetime named outside the marked input, under both targets,
//   with each case named in the failure message.
#[test]
fn each_marked_input_takes_its_walk_lifetime_case() {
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
            name: "receiver, `&`, method lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m<'b>(#[dispatch] &'b self) -> &'b str; }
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
            name: "receiver, `&mut`, elided",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m(#[dispatch] &mut self, k: u8); }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, `&mut`, trait lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<'t> { fn m(#[dispatch] &'t mut self) -> &'t mut u8; }
            },
            param: "__Context__",
            walk_lifetimes: &["'t"],
            use_bound: UseBound::Fixed("'t"),
        },
        Case {
            name: "receiver, async owned",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m(#[dispatch] self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Plain,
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
            name: "receiver, async `&`, output borrows the receiver",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m(#[dispatch] &self) -> &str; }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, async `&mut`, lifetime only in the receiver",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m(#[dispatch] &mut self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, `&mut`, method lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m<'b>(#[dispatch] &'b mut self) -> &'b mut u8; }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, `&mut`, `'static`",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { fn m(#[dispatch] &'static mut self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Fixed("'static"),
        },
        Case {
            name: "receiver, async `&mut`, output borrows the receiver",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m(#[dispatch] &mut self) -> &mut u8; }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, async `&`, method lifetime only in the receiver",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m<'b>(#[dispatch] &'b self) -> u8; }
            },
            param: "__Context__",
            walk_lifetimes: &[],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "receiver, async `&`, method lifetime named in the output",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM { async fn m<'b>(#[dispatch] &'b self) -> &'b str; }
            },
            param: "__Context__",
            walk_lifetimes: &["'__a__"],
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
            name: "argument, `&`, method lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m<'b>(&self, #[dispatch] value: &'b T) -> &'b str; }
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
            name: "argument, `&mut`, elided",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m(&self, #[dispatch] value: &mut T); }
            },
            param: "T",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "argument, `&mut`, method lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m<'b>(&self, #[dispatch] value: &'b mut T) -> &'b mut u8; }
            },
            param: "T",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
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
        Case {
            name: "argument, async `&`, lifetime named in another input and the output",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> {
                    async fn m<'b>(&self, #[dispatch] value: &'b T, other: &'b str) -> &'b str;
                }
            },
            param: "T",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "argument, `&mut`, trait lifetime",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<'t, T> { fn m(&self, #[dispatch] value: &'t mut T) -> &'t mut u8; }
            },
            param: "T",
            walk_lifetimes: &["'t"],
            use_bound: UseBound::Fixed("'t"),
        },
        Case {
            name: "argument, `&mut`, `'static`",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { fn m(&self, #[dispatch] value: &'static mut T) -> u8; }
            },
            param: "T",
            walk_lifetimes: &[],
            use_bound: UseBound::Fixed("'static"),
        },
        Case {
            name: "argument, async `&mut`, lifetime only in the argument",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { async fn m(&self, #[dispatch] value: &mut T) -> u8; }
            },
            param: "T",
            walk_lifetimes: &[],
            use_bound: UseBound::Quantified,
        },
        Case {
            name: "argument, async `&mut`, method lifetime named in another input and the output",
            item: quote! {
                #[derive_dispatch]
                pub trait CanM<T> { async fn m<'b>(&self, #[dispatch] value: &'b mut T, other: &'b str) -> &'b str; }
            },
            param: "T",
            walk_lifetimes: &["'__a__"],
            use_bound: UseBound::Quantified,
        },
    ];

    for case in &cases {
        check_case(case);
    }
}
