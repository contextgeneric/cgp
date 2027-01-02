//! `DispatchSpec::for_component` on a component's provider trait and records, checked against
//! its postcondition: the hidden traits' name and visibility, the dispatched parameter, the
//! associated types, the projections, and each method's marked index.

use cgp_macro_core::types::attributes::extract_dispatch;
use cgp_macro_core::types::dispatch::{DispatchForm, DispatchMacro, DispatchSpec};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Ident, ItemTrait};

fn ident(name: &str) -> Ident {
    Ident::new(name, proc_macro2::Span::call_site())
}

/// The specification of the component whose consumer trait is `consumer`, with its markers, and
/// whose provider trait is `provider`, as `#[cgp_component]` would derive it.
fn spec(consumer: TokenStream, provider: TokenStream, imported: &[&str]) -> DispatchSpec {
    let consumer: ItemTrait = syn::parse2(consumer).unwrap();
    let provider: ItemTrait = syn::parse2(provider).unwrap();
    let imported: Vec<Ident> = imported.iter().map(|name| ident(name)).collect();
    let (_, records) =
        extract_dispatch(&consumer, &imported, DispatchMacro::DeriveDispatch).unwrap();

    DispatchSpec::for_component(&provider, &records, &ident("__Context__")).unwrap()
}

// Property: the postcondition of `DispatchSpec::for_component` under argument dispatch: the
//   provider trait's name and visibility, the target's type parameter, the trait's own
//   associated types in order, no projections, and each method's marked index counting the
//   context argument exactly when the consumer method has a receiver.
// Inputs: a method with a receiver whose marked argument comes after another, and one without
//   a receiver whose marked argument comes first, which tell an index that ignores the receiver
//   from one that always counts it.
#[test]
fn argument_dispatch_counts_the_context_only_after_a_receiver() {
    let spec = spec(
        quote::quote! {
            pub trait CanM<T> {
                type Out: Clone;
                fn a(&self, x: u8, #[dispatch] value: &T) -> Self::Out;
                fn b(#[dispatch] value: T) -> u8;
            }
        },
        quote::quote! {
            pub trait M<__Context__, T> {
                type Out: Clone;
                fn a(__context__: &__Context__, x: u8, value: &T) -> Self::Out;
                fn b(value: T) -> u8;
            }
        },
        &[],
    );

    assert_eq!(
        spec.prefix(),
        "M",
        "the hidden traits take the provider trait's name"
    );
    assert_eq!(
        spec.vis().to_token_stream().to_string(),
        "pub",
        "and its visibility"
    );
    assert_eq!(
        spec.param(),
        "T",
        "the walk dispatches on the target's parameter"
    );
    assert_eq!(
        spec.associated_types()
            .iter()
            .map(|assoc_type| {
                (
                    assoc_type.ident.to_string(),
                    assoc_type.bounds.to_token_stream().to_string(),
                )
            })
            .collect::<Vec<_>>(),
        [("Out".to_owned(), "Clone".to_owned())],
        "every variant agrees on the trait's own associated type, with its bounds",
    );
    assert!(
        spec.projections().is_empty(),
        "argument dispatch has no projections"
    );

    let indexes: Vec<(String, usize)> = spec
        .methods()
        .iter()
        .map(|method| (method.ident().to_string(), method.marked_index()))
        .collect();
    assert_eq!(
        indexes,
        [("a".to_owned(), 2), ("b".to_owned(), 0)],
        "the marked index counts the context argument only after a receiver",
    );
    assert_eq!(
        spec.methods()[0].form(),
        &DispatchForm::Ref(None),
        "`a` takes `&T`"
    );
}

// Property: the postcondition of `DispatchSpec::for_component` under receiver dispatch: the
//   context as the dispatched parameter, each imported type that a method projects on it as a
//   projection, and the context argument as each method's marked input.
// Inputs: an imported `Error` that one method projects and one that no method names, which
//   tell the projections from the imported types.
#[test]
fn receiver_dispatch_marks_the_context_and_projects_its_imports() {
    let spec = spec(
        quote::quote! {
            pub trait CanCheck {
                fn check(#[dispatch] &self) -> Result<(), Error>;
                fn count(#[dispatch] &mut self, step: u8) -> u8;
            }
        },
        quote::quote! {
            pub trait Checker<__Context__> {
                fn check(
                    __context__: &__Context__,
                ) -> Result<(), <__Context__ as HasErrorType>::Error>;
                fn count(__context__: &mut __Context__, step: u8) -> u8;
            }
        },
        &["Error", "Unused"],
    );

    assert_eq!(
        spec.param(),
        "__Context__",
        "the walk dispatches on the context"
    );
    assert_eq!(
        spec.projections()
            .iter()
            .map(|projection| projection.param.to_string())
            .collect::<Vec<_>>(),
        ["__Error__"],
        "only the projected import becomes a projection",
    );
    assert!(
        spec.methods()
            .iter()
            .all(|method| method.marked_index() == 0),
        "each method dispatches on its context argument",
    );
}
