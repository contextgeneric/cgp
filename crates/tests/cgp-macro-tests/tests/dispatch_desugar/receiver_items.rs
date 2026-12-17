//! The items that `#[derive_dispatch]` generates for a component that dispatches on its
//! receiver, checked against `to_receiver_dispatch_items`'s postcondition through the real
//! `#[cgp_component]` expansion.

use quote::{ToTokens, quote};
use syn::{File, FnArg, GenericParam, Item, ItemImpl, ItemTrait, TraitItem};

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
                if item_trait.ident.to_string().starts_with("__Validator__") =>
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

// Property: the postcondition of `to_receiver_dispatch_items`: one walk trait per method, in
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
            "__Validator__method__validate",
            "__Validator__method__consume"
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

        let expected: &[&str] = if walk.ident == "__Validator__method__consume" {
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
        "__Validator__method__validate",
        "__Validator__method__consume",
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
