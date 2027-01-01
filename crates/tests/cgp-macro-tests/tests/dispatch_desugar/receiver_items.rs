//! The items that `#[derive_dispatch]` generates for a component that dispatches on its
//! receiver, checked against `to_component_dispatch_items`'s postcondition through the real
//! `#[cgp_component]` expansion.

use quote::{ToTokens, quote};
use syn::{File, FnArg, GenericParam, Item, ItemImpl, ItemTrait, TraitItem, TypeParamBound};

/// Expands a receiver-dispatched component that imports `Error`, with a borrowed and an owned
/// receiver.
fn expand() -> File {
    let tokens = cgp_macro_lib::cgp_component(
        quote!(Validator),
        quote! {
            #[derive_dispatch]
            #[use_type(HasErrorType.Error)]
            pub trait CanValidate {
                fn validate(#[dispatch] &self) -> Result<(), Error>;

                fn consume(#[dispatch] self, limit: u32) -> Result<u32, Error>;
            }
        },
    )
    .unwrap();

    syn::parse2(tokens).unwrap()
}

fn walk_traits(file: &File) -> Vec<&ItemTrait> {
    file.items
        .iter()
        .filter_map(|item| match item {
            Item::Trait(item_trait)
                if item_trait.ident.to_string().starts_with("__CgpDispatch") =>
            {
                Some(item_trait)
            }
            _ => None,
        })
        .collect()
}

fn impls_of<'a>(file: &'a File, trait_ident: &str, self_prefix: &str) -> Vec<&'a ItemImpl> {
    file.items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(item_impl) => {
                let (_, path, _) = item_impl.trait_.as_ref()?;
                let matches = path.segments.last()?.ident == trait_ident
                    && item_impl
                        .self_ty
                        .to_token_stream()
                        .to_string()
                        .contains(self_prefix);
                matches.then_some(item_impl)
            }
            _ => None,
        })
        .collect()
}

fn where_clause_text(item_impl: &ItemImpl) -> String {
    item_impl
        .generics
        .where_clause
        .to_token_stream()
        .to_string()
}

// Property: the postcondition of `to_component_dispatch_items`: one walk trait per method, in
//   order; each walk takes a parameter `__Error__` for the imported `Error` and no context
//   parameter, and its `dispatch` method takes the extractor first, with the context argument
//   dropped and the other arguments kept.
// Inputs: two methods, one with a borrowed receiver and one with an owned receiver and an extra
//   argument, so the dropped context and the kept argument are each observable.
#[test]
fn each_walk_drops_the_context_and_takes_the_imported_type() {
    let file = expand();
    let walks = walk_traits(&file);

    let names: Vec<String> = walks.iter().map(|walk| walk.ident.to_string()).collect();
    assert_eq!(
        names,
        [
            "__CgpDispatchWalk__Validator__validate",
            "__CgpDispatchWalk__Validator__consume"
        ]
    );

    for walk in &walks {
        let params: Vec<String> = walk
            .generics
            .params
            .iter()
            .filter_map(|param| match param {
                GenericParam::Type(type_param) => Some(type_param.ident.to_string()),
                _ => None,
            })
            .collect();

        assert!(
            params.contains(&"__Error__".to_owned()),
            "`{}` takes `__Error__`: {params:?}",
            walk.ident
        );
        assert!(
            !params.contains(&"__Context__".to_owned()),
            "`{}` takes no context parameter: {params:?}",
            walk.ident
        );

        let Some(TraitItem::Fn(dispatch)) = walk.items.first() else {
            panic!("`{}` declares `dispatch`", walk.ident);
        };
        let inputs: Vec<String> = dispatch
            .sig
            .inputs
            .iter()
            .map(|input| match input {
                FnArg::Typed(argument) => argument.ty.to_token_stream().to_string(),
                FnArg::Receiver(_) => "self".to_owned(),
            })
            .collect();

        let expected: &[&str] = if walk.ident == "__CgpDispatchWalk__Validator__consume" {
            &["__Extractor__", "u32"]
        } else {
            &["__Extractor__"]
        };
        assert_eq!(
            inputs, expected,
            "the inputs of `{}`'s `dispatch`",
            walk.ident
        );
        assert!(
            dispatch
                .sig
                .output
                .to_token_stream()
                .to_string()
                .contains("__Error__"),
            "`{}`'s `dispatch` returns the walk's `__Error__`",
            walk.ident
        );
    }
}

// Property: each walk's `Either` impl requires the payload to share the enum's imported type,
//   as `__Value__: HasErrorType<Error = __Error__>`, and calls the inner provider with the
//   payload as its context, as `__Inner__: Validator<__Value__>`; the `UseDispatch` impl reads
//   the extractor from the context and passes the context's own `Error` to each walk.
// Inputs: the same component, both of whose walks name the imported type.
#[test]
fn the_either_impl_requires_each_payload_to_share_the_imported_type() {
    let file = expand();

    for walk in [
        "__CgpDispatchWalk__Validator__validate",
        "__CgpDispatchWalk__Validator__consume",
    ] {
        let either = impls_of(&file, walk, "Either");
        assert_eq!(either.len(), 1, "the `Either` impls of `{walk}`");

        let bounds = where_clause_text(either[0]);
        assert!(
            bounds.contains("__Value__ : HasErrorType < Error = __Error__ >"),
            "`{walk}`'s `Either` impl requires the shared `Error`: {bounds}"
        );
        assert!(
            bounds.contains("__Inner__ : Validator < __Value__ >"),
            "`{walk}`'s `Either` impl calls `__Inner__` on the payload: {bounds}"
        );
    }

    let use_dispatch = impls_of(&file, "Validator", "UseDispatch");
    assert_eq!(use_dispatch.len(), 1, "the `UseDispatch` impl");

    let bounds = where_clause_text(use_dispatch[0]);
    assert!(
        bounds.contains("__Context__ : :: cgp :: macro_prelude :: HasFields"),
        "`UseDispatch` reads the extractor from the context: {bounds}"
    );
    assert!(
        bounds.contains("< __Context__ as HasErrorType > :: Error"),
        "`UseDispatch` passes the context's `Error` to the walks: {bounds}"
    );
}

/// The `dispatch` method of the walk `walk_ident` in the expansion of `item`.
fn walk_dispatch(item: proc_macro2::TokenStream, walk_ident: &str) -> syn::TraitItemFn {
    let tokens = cgp_macro_lib::cgp_component(quote!(Caller), item).unwrap();
    let file: File = syn::parse2(tokens).unwrap();

    file.items
        .iter()
        .find_map(|item| match item {
            Item::Trait(item_trait) if item_trait.ident == walk_ident => {
                match item_trait.items.first() {
                    Some(TraitItem::Fn(dispatch)) => Some(dispatch.clone()),
                    _ => None,
                }
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("the expansion defines `{walk_ident}`"))
}

// Property: under a borrowed receiver, the walk's `dispatch` returns its borrow for `'__a__`, the
//   lifetime of the extractor that replaces the receiver: a method lifetime that the receiver
//   names leaves the method's generics and becomes `'__a__`, and an elided return lifetime, which
//   the receiver's elision gives the receiver's, becomes `'__a__` too.
// Inputs: a named `&'a self` with `-> &'a str`, and an elided `&self` with `-> &str`, the two
//   forms whose walk would otherwise return a lifetime the extractor does not carry.
#[test]
fn the_walk_returns_the_receivers_borrow_for_its_own_lifetime() {
    let named = walk_dispatch(
        quote! {
            #[derive_dispatch]
            pub trait CanCall {
                fn call<'a>(#[dispatch] &'a self) -> &'a str;
            }
        },
        "__CgpDispatchWalk__Caller__call",
    );
    assert!(
        named.sig.generics.params.is_empty(),
        "the named receiver lifetime leaves the walk's generics: {}",
        named.sig.generics.to_token_stream()
    );
    assert_eq!(
        named.sig.output.to_token_stream().to_string(),
        "-> & '__a__ str"
    );

    let elided = walk_dispatch(
        quote! {
            #[derive_dispatch]
            pub trait CanCall {
                fn call(#[dispatch] &self) -> &str;
            }
        },
        "__CgpDispatchWalk__Caller__call",
    );
    assert_eq!(
        elided.sig.output.to_token_stream().to_string(),
        "-> & '__a__ str"
    );
}

// Property: a marked borrow that names a lifetime the method does not declare, here the trait's
//   `'a` in `&'a self`, keeps that lifetime: the walk takes no `'__a__`, its `dispatch` returns
//   `&'a str`, and the `UseDispatch` impl bounds the walk at `'a`, with `__Context__: 'a`, and
//   without a `for<'__a__>` bound.
// Inputs: a trait lifetime parameter on the receiver, the one form whose lifetime the walk must
//   not quantify.
#[test]
fn a_trait_lifetime_on_the_receiver_stays_fixed() {
    let tokens = cgp_macro_lib::cgp_component(
        quote!(Caller),
        quote! {
            #[derive_dispatch]
            pub trait CanCall<'a> {
                fn call(#[dispatch] &'a self) -> &'a str;
            }
        },
    )
    .unwrap();
    let file: File = syn::parse2(tokens).unwrap();

    let dispatch = walk_dispatch(
        quote! {
            #[derive_dispatch]
            pub trait CanCall<'a> {
                fn call(#[dispatch] &'a self) -> &'a str;
            }
        },
        "__CgpDispatchWalk__Caller__call",
    );
    assert_eq!(
        dispatch.sig.output.to_token_stream().to_string(),
        "-> & 'a str"
    );

    let walk = walk_traits_named(&file, "__CgpDispatchWalk__Caller__call");
    let lifetimes: Vec<String> = walk
        .generics
        .lifetimes()
        .map(|param| param.lifetime.to_string())
        .collect();
    assert_eq!(
        lifetimes,
        ["'a"],
        "the walk takes the trait's lifetime only"
    );

    let use_dispatch = impls_of(&file, "Caller", "UseDispatch");
    assert_eq!(use_dispatch.len(), 1, "the `UseDispatch` impl");
    let bounds = where_clause_text(use_dispatch[0]);
    assert!(
        bounds.contains("__Context__ : 'a"),
        "`UseDispatch` requires the context to outlive `'a`: {bounds}"
    );
    assert!(
        !bounds.contains("for <"),
        "`UseDispatch` quantifies no lifetime: {bounds}"
    );
}

fn walk_traits_named<'a>(file: &'a File, ident: &str) -> &'a ItemTrait {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Trait(item_trait) if item_trait.ident == ident => Some(item_trait),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the expansion defines `{ident}`"))
}

// Property: the postcondition of `imported_projections`: each imported type's walk parameter is
//   `__X__` for its associated type `X`, whatever alias the trait writes it as, in the order the
//   signature first names them, and a second import of another `X` takes `__X1__`; each `Either`
//   impl requires the payload to share each one through its own trait.
// Inputs: an import renamed with `as` beside a second trait's type of the same name, the two
//   inputs where naming the parameter from the written name or the bare associated name fails.
#[test]
fn imported_types_take_distinct_parameters_named_by_their_associated_type() {
    let tokens = cgp_macro_lib::cgp_component(
        quote!(Annotator),
        quote! {
            #[derive_dispatch]
            #[use_type(HasErrorType.{Error as Failure}, HasNoteType.{Error as Note})]
            pub trait CanAnnotate {
                fn annotate(#[dispatch] &self) -> Result<Note, Failure>;
            }
        },
    )
    .unwrap();
    let file: File = syn::parse2(tokens).unwrap();

    let walk = walk_traits_named(&file, "__CgpDispatchWalk__Annotator__annotate");
    let params: Vec<String> = walk
        .generics
        .type_params()
        .map(|param| param.ident.to_string())
        .collect();
    assert_eq!(
        params,
        ["__Inner__", "__Extractor__", "__Error__", "__Error1__"]
    );

    let either = impls_of(&file, "__CgpDispatchWalk__Annotator__annotate", "Either");
    assert_eq!(either.len(), 1, "the walk's `Either` impl");
    let bounds = where_clause_text(either[0]);
    for bound in [
        // `Note` comes first in `Result<Note, Failure>`.
        "__Value__ : HasNoteType < Error = __Error__ >",
        "__Value__ : HasErrorType < Error = __Error1__ >",
    ] {
        assert!(
            bounds.contains(bound),
            "the `Either` impl requires `{bound}`: {bounds}"
        );
    }
}

// Property: the walk's parameter for an imported type takes `?Sized` exactly when every method
//   names the type only as the target of a reference, since any other place may need its size.
// Inputs: the return types where the type stands behind a reference, alone or inside another
//   type, those where it does not, though a reference surrounds it, and a second method that takes
//   the type by value beside a borrow in the first.
#[test]
fn an_import_named_only_behind_references_may_be_unsized() {
    let cases = [
        (quote!(&Name), quote!(), true),
        (quote!(&mut Name), quote!(), true),
        (quote!(Option<&Name>), quote!(), true),
        (quote!(Name), quote!(), false),
        (quote!(&Vec<Name>), quote!(), false),
        (quote!(&[Name]), quote!(), false),
        (
            quote!(&Name),
            quote!(
                fn rename(#[dispatch] &self, name: Name);
            ),
            false,
        ),
    ];

    for (output, second_method, may_be_unsized) in cases {
        let tokens = cgp_macro_lib::cgp_component(
            quote!(NameReader),
            quote! {
                #[derive_dispatch]
                #[use_type(HasNameType.Name)]
                pub trait CanReadName {
                    fn read(#[dispatch] &self) -> #output;
                    #second_method
                }
            },
        )
        .unwrap();
        let file: File = syn::parse2(tokens).unwrap();

        for walk in walk_traits(&file) {
            let param = walk
                .generics
                .type_params()
                .find(|param| param.ident == "__Name__")
                .unwrap_or_else(|| panic!("the walk for `{output}` has `__Name__`"));
            let bounds: Vec<TypeParamBound> = param.bounds.iter().cloned().collect();
            let expected: Vec<TypeParamBound> = if may_be_unsized {
                vec![syn::parse_quote!(?Sized)]
            } else {
                Vec::new()
            };
            assert!(
                bounds == expected,
                "returning `{output}` beside `{second_method}`: `{}`",
                param.to_token_stream()
            );
        }
    }
}
