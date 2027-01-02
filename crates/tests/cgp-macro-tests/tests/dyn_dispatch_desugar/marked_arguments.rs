//! What `DynDispatchSpec::parse` reads from the markers of a trait, over every form that a marked
//! receiver or argument can have.

use cgp_macro_core::types::attributes::extract_dispatch;
use cgp_macro_core::types::dispatch::{DispatchMacro, DynDispatchMethod, DynDispatchSpec};
use proc_macro2::TokenStream;
use quote::quote;

use super::{ident, parse};

/// Parses the markers of `tokens` as a trait with both dispatch attributes, whose marker pass
/// accepts every form, so each refusal is that of `DynDispatchSpec::parse`.
fn parse_spec(tokens: TokenStream) -> syn::Result<DynDispatchSpec> {
    let (stripped, records) =
        extract_dispatch(&parse(tokens), &[], DispatchMacro::DeriveDispatch).unwrap();

    DynDispatchSpec::parse(&stripped, &records)
}

// Property: for all traits that mark an argument of type `&'l T` or `&'l mut T` in each method,
//   the specification has `T`, and for each method in order its name, the argument's index among
//   all inputs, and the borrow's lifetime and `mut` as written.
// Inputs: each borrowed form with and without a lifetime, in one method of its own, at an index
//   that differs from the method's position and from the index without the receiver.
#[test]
fn records_each_borrowed_argument() {
    let forms = [
        (quote!(&T), None, false),
        (quote!(&'a T), Some(parse(quote!('a))), false),
        (quote!(&mut T), None, true),
        (quote!(&'a mut T), Some(parse(quote!('a))), true),
    ];

    for (marked_type, lifetime, is_mut) in forms {
        let spec = parse_spec(quote! {
            trait CanProbe<U, T> {
                type Output;
                fn first<'a>(&self, other: U, #[dispatch] value: #marked_type);
                fn second(#[dispatch] value: &T);
            }
        })
        .unwrap();

        assert_eq!(spec.param(), "T");
        assert_eq!(spec.needs_deref_mut(), is_mut, "for `{marked_type}`");
        assert_eq!(
            spec.method(&ident("first")).unwrap(),
            &DynDispatchMethod {
                ident: ident("first"),
                index: 2,
                lifetime,
                mutability: is_mut.then(Default::default),
            },
            "for `{marked_type}`"
        );
        assert_eq!(spec.method(&ident("second")).unwrap().index, 0);
        assert!(
            spec.method(&ident("third")).is_err(),
            "the trait has no `third`"
        );
    }
}

// Property: for all traits that mark a receiver, or an argument by value, in some method, `parse`
//   is an error.
// Inputs: every form of a receiver; and an argument by value in the second of two methods, where
//   the first one is borrowed.
#[test]
fn refuses_a_receiver_and_an_owned_argument() {
    for receiver in [
        quote!(self),
        quote!(&self),
        quote!(&'a self),
        quote!(&mut self),
        quote!(&'a mut self),
    ] {
        let error = parse_spec(quote! {
            trait HasArea {
                fn area<'a>(#[dispatch] #receiver) -> f64;
            }
        })
        .unwrap_err();

        assert!(
            error.to_string().contains("not on the receiver"),
            "for `{receiver}`: {error}"
        );
    }

    let error = parse_spec(quote! {
        trait CanProbe<T> {
            fn first(&self, #[dispatch] value: &T);
            fn second(&self, #[dispatch] value: T);
        }
    })
    .unwrap_err();

    assert!(error.to_string().contains("needs a borrowed"), "{error}");
}
