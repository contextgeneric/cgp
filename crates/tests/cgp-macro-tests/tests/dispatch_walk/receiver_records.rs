//! `receiver_records` on a plain trait, checked against its postcondition: one record per
//! method at the receiver with the receiver's form, the trait's own associated types, and no
//! imported types; and its two rejections.

use cgp_macro_core::types::dispatch::{
    DispatchForm, DispatchMethodRecord, DispatchPosition, DispatchTarget, receiver_records,
};
use quote::quote;
use syn::Lifetime;

use super::{ident, parse_trait};

fn lifetime(name: &str) -> Lifetime {
    Lifetime::new(name, proc_macro2::Span::call_site())
}

// Property: the postcondition of `receiver_records`: the `Receiver` target, one record per
//   method in the trait's order at the `Receiver` position, with `Owned` for `self`, `Ref(l)` for
//   `&'l self`, and `Mut(l)` for `&'l mut self`, `l` the written lifetime or none; the trait's own
//   associated types in order; and no imported types.
// Inputs: every receiver form, each with and without a written lifetime where it can take one,
//   beside arguments, a default body, and two associated types between the methods, which tell
//   the trait's order from an order by kind.
#[test]
fn records_every_receiver_with_its_form_in_order() {
    let records = receiver_records(&parse_trait(quote! {
        pub trait CanShape<'a> {
            fn owned(self) -> u8;
            type Unit;
            fn shared(&self, x: u8) -> u8;
            fn shared_named(&'a self) -> &'a str;
            type Scale: Clone;
            fn exclusive(&mut self) { }
            fn exclusive_named<'b>(&'b mut self, y: &'b str);
        }
    }))
    .unwrap();

    let expected = [
        ("owned", DispatchForm::Owned),
        ("shared", DispatchForm::Ref(None)),
        ("shared_named", DispatchForm::Ref(Some(lifetime("'a")))),
        ("exclusive", DispatchForm::Mut(None)),
        ("exclusive_named", DispatchForm::Mut(Some(lifetime("'b")))),
    ]
    .map(|(name, form)| DispatchMethodRecord {
        ident: ident(name),
        position: DispatchPosition::Receiver,
        form,
    });

    assert_eq!(
        records.target,
        DispatchTarget::Receiver,
        "the target is the receiver"
    );
    assert_eq!(records.methods, expected, "one record per method, in order");
    assert_eq!(
        records.associated_types,
        [ident("Unit"), ident("Scale")],
        "the trait's own associated types, in order"
    );
    assert!(
        records.imported_types.is_empty(),
        "a plain trait imports no types"
    );
}

// Property: `receiver_records` rejects a method whose first input is not a receiver and a typed
//   receiver, each with the message that `#[cgp_auto_dispatch]` gives it.
// Inputs: a method without inputs, one whose only input is an argument, and two typed
//   receivers.
#[test]
fn rejects_a_method_without_a_plain_receiver() {
    let cases = [
        (
            quote!(
                fn area() -> f64;
            ),
            "Dispatcher method must have a self argument",
        ),
        (
            quote!(
                fn area(x: u8) -> f64;
            ),
            "Dispatcher method must have a self argument",
        ),
        (
            quote!(
                fn area(self: Box<Self>) -> f64;
            ),
            "Dispatcher method receiver must be `self`, `&self`, or `&mut self`",
        ),
        (
            quote!(
                fn area(self: &Self) -> f64;
            ),
            "Dispatcher method receiver must be `self`, `&self`, or `&mut self`",
        ),
    ];

    for (method, message) in cases {
        let error = receiver_records(&parse_trait(quote!(pub trait HasArea { #method })))
            .err()
            .unwrap_or_else(|| panic!("`{method}` was accepted"));

        assert_eq!(error.to_string(), message, "the rejection of `{method}`");
    }
}
