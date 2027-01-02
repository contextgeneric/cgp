//! The signature that `to_dyn_dispatch_signature` gives a method of the provider trait, over every
//! position of the marked argument and every way to take the context.

use cgp_macro_core::types::cgp_component::to_dyn_dispatch_signature;
use cgp_macro_core::types::dispatch::DynDispatchMethod;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::Signature;

use super::{ident, parse};

fn check_signature(signature: TokenStream, marked: DynDispatchMethod, expected: TokenStream) {
    let actual = to_dyn_dispatch_signature(&parse(signature.clone()), &marked).unwrap();
    let expected: Signature = parse(expected);

    assert_eq!(
        actual.to_token_stream().to_string(),
        expected.to_token_stream().to_string(),
        "the dyn signature of `{signature}`"
    );
}

fn borrowed_at(index: usize) -> DynDispatchMethod {
    DynDispatchMethod {
        ident: ident("probe"),
        index,
        lifetime: None,
        mutability: None,
    }
}

// Property: the postcondition of `to_dyn_dispatch_signature` on the inputs: the receiver comes
//   first, and every input but the marked one follows in its order.
// Inputs: the context by `&`, by `&mut`, by value, and absent, and the marked argument in front of
//   two others, between them, and behind them. The others have one type, so that only their names
//   and order tell them apart.
#[test]
fn moves_the_marked_argument_in_front_and_keeps_the_order_of_the_others() {
    let contexts = [
        vec![quote!(c: &C)],
        vec![quote!(c: &mut C)],
        vec![quote!(c: C)],
        vec![],
    ];

    for context in &contexts {
        for position in 0..3 {
            let mut arguments = vec![quote!(left: u8), quote!(right: u8)];
            let others = [context.clone(), arguments.clone()].concat();
            arguments.insert(position, quote!(value: &T));

            check_signature(
                quote!(fn probe(#(#context,)* #(#arguments),*) -> u8),
                borrowed_at(context.len() + position),
                quote!(fn dyn_probe(&self, #(#others),*) -> u8),
            );
        }
    }
}

// Property: the postcondition of `to_dyn_dispatch_signature` on the rest: the receiver borrows as
//   the marked argument does, no parameter has a `mut` of its own, and the qualifiers, generics,
//   output, and `where` clause stay.
// Inputs: a named lifetime that the output keeps, an exclusive borrow, and a `mut` parameter, in a
//   signature with each other part; and a raw name.
#[test]
fn keeps_the_borrow_and_the_rest_of_the_signature() {
    check_signature(
        quote!(async unsafe fn probe<'a, 'c>(c: &'c C, mut n: u8, value: &'a mut T) -> &'a u8 where 'c: 'a),
        DynDispatchMethod {
            index: 2,
            lifetime: Some(parse(quote!('a))),
            mutability: Some(Default::default()),
            ..borrowed_at(2)
        },
        quote!(async unsafe fn dyn_probe<'a, 'c>(&'a mut self, c: &'c C, n: u8) -> &'a u8 where 'c: 'a),
    );

    check_signature(
        quote!(fn r#type(value: &T)),
        borrowed_at(0),
        quote!(fn dyn_type(&self)),
    );
}
