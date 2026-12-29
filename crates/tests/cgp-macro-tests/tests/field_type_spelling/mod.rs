//! A getter's return type and an `#[implicit]` argument's type read the same field however the type
//! is spelled: behind a `$t:ty` fragment, in parentheses, or through a path.

use cgp_macro_core::functions::parse_field_type_with;
use proc_macro2::{Delimiter, Group, TokenStream};
use quote::{ToTokens, quote};
use syn::{Type, parse_quote, parse2};

/// The read of `ty`: the field type's tokens, the form of the read, and whether it is mutable.
fn read_of(ty: &TokenStream, borrow_str: bool) -> (String, String, bool) {
    let ty: Type = parse2(ty.clone()).unwrap();
    let (field_type, mode, field_mut) =
        parse_field_type_with(&ty, &Some(parse_quote!(mut)), borrow_str).unwrap();

    (
        field_type.to_token_stream().to_string(),
        format!("{mode:?}"),
        field_mut.is_some(),
    )
}

/// The tokens as a `$t:ty` fragment and as a type in parentheses.
fn enclosed(ty: &TokenStream) -> [TokenStream; 2] {
    [Delimiter::None, Delimiter::Parenthesis]
        .map(|delimiter| Group::new(delimiter, ty.clone()).to_token_stream())
}

fn assert_same_read(spelled: &TokenStream, plain: &TokenStream) {
    for borrow_str in [false, true] {
        assert_eq!(
            read_of(spelled, borrow_str),
            read_of(plain, borrow_str),
            "`{spelled}` reads as `{plain}` with borrow_str = {borrow_str}",
        );
    }
}

// Property: for every form of a read, a type in a group or in parentheses, also in both, gives the
// field type, the form, and the mutability of the type inside.
// Concern: a borrow with a written lifetime compiles by value too, so a hidden one could go unseen.
// Handled: a lifetime does not decide the form, so `(&'static str)` is a borrow too.
#[test]
fn an_enclosed_type_reads_as_the_type_inside() {
    for plain in [
        quote!(&str),
        quote!(&mut str),
        quote!(&'static str),
        quote!(&[u8]),
        quote!(&mut [u8]),
        quote!(&String),
        quote!(Option<&str>),
        quote!(Option<&mut u8>),
        quote!(MRef<'_, String>),
        quote!(u32),
    ] {
        for once in enclosed(&plain) {
            assert_same_read(&once, &plain);

            for twice in enclosed(&once) {
                assert_same_read(&twice, &plain);
            }
        }
    }
}

// Property: the same for the referent of a reference, alone or in an `Option`, and for the
// reference in an `Option`.
#[test]
fn an_enclosed_referent_reads_as_the_type_inside() {
    for referent in [quote!(str), quote!([u8]), quote!(String), quote!(dyn Debug)] {
        for spelled in enclosed(&referent) {
            assert_same_read(&quote!(&#spelled), &quote!(&#referent));
            assert_same_read(&quote!(&mut #spelled), &quote!(&mut #referent));
        }
    }

    for referent in [quote!(str), quote!(String)] {
        for spelled in enclosed(&referent) {
            assert_same_read(&quote!(Option<&#spelled>), &quote!(Option<&#referent>));
        }

        for spelled in enclosed(&quote!(&#referent)) {
            assert_same_read(&quote!(Option<#spelled>), &quote!(Option<&#referent>));
        }
    }
}

// Property: a path that ends in `MRef` reads as the bare name, and one that ends in `Option` reads
// the field through the author's path, which holds also where the bare name is not in scope.
#[test]
fn a_path_reads_by_its_last_segment() {
    assert_same_read(
        &quote!(cgp::core::field::types::MRef<'_, String>),
        &quote!(MRef<'_, String>),
    );

    for (spelled, borrow_str, field_type, mode) in [
        (
            quote!(core::option::Option<&u8>),
            true,
            quote!(core::option::Option<u8>),
            "OptionRef",
        ),
        (
            quote!(core::option::Option<&str>),
            false,
            quote!(core::option::Option<String>),
            "OptionStr",
        ),
        (
            quote!(core::option::Option<&str>),
            true,
            quote!(str),
            "OptionStr",
        ),
    ] {
        assert_eq!(
            read_of(&spelled, borrow_str),
            (field_type.to_string(), mode.to_owned(), false),
            "read of `{spelled}` with borrow_str = {borrow_str}",
        );
    }
}

// Concern: an associated type called `Option` has the same last segment.
// Handled: a path that starts at a type, as `<X as T>::Option<&u8>`, is never one of the two.
// Property: such a type is read by value.
#[test]
fn an_associated_type_is_read_by_value() {
    let ty = quote!(<App as HasTypes>::Option<&'static u8>);

    assert_eq!(
        read_of(&ty, true),
        (ty.to_string(), "Copy".to_owned(), false),
    );
}
