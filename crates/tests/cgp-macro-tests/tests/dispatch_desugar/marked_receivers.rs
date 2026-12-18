//! The record of a marked receiver: its form for each receiver, and the imported types that
//! receiver dispatch keeps for the equality bounds.

use cgp_macro_core::types::attributes::{DispatchForm, DispatchPosition, DispatchTarget};
use quote::quote;
use syn::Lifetime;

use super::{extract, ident};

// Property: for all receivers `self`, `mut self`, `&self`, `&'a self`, and `&mut self` carrying
//   the marker, `extract_dispatch` records `Receiver`, the form `Owned`, `Owned`, `Ref(None)`,
//   `Ref(Some('a))`, and `Mut(None)` in turn, and the target `Receiver`.
// Inputs: every receiver that the marker accepts, a small domain checked whole.
#[test]
fn records_the_form_of_each_marked_receiver() {
    let lifetime_a: Lifetime = syn::parse_quote!('a);
    let receivers = [
        (quote!(self), DispatchForm::Owned),
        (quote!(mut self), DispatchForm::Owned),
        (quote!(&self), DispatchForm::Ref(None)),
        (quote!(&'a self), DispatchForm::Ref(Some(lifetime_a))),
        (quote!(&mut self), DispatchForm::Mut(None)),
    ];

    for (receiver, form) in receivers {
        let tokens = quote! {
            pub trait HasArea {
                fn area<'a>(#[dispatch] #receiver, scale: u32) -> f64;
            }
        };

        let (_, records) = extract(tokens.clone(), &[]);

        assert_eq!(
            records.target,
            DispatchTarget::Receiver,
            "the target of `{tokens}`"
        );
        assert_eq!(records.methods[0].position, DispatchPosition::Receiver);
        assert_eq!(records.methods[0].form, form, "the form of `{tokens}`");
    }
}

// Property: under receiver dispatch, `imported_types` holds the `#[use_type]` names it was
//   given, in order, and a trait's own associated type projected on `Self` passes.
#[test]
fn keeps_the_imported_types_under_receiver_dispatch() {
    let (_, records) = extract(
        quote! {
            pub trait CanValidate {
                type Report;

                fn validate(#[dispatch] &self) -> Result<Self::Report, Error>;
            }
        },
        &["Error", "Warning"],
    );

    assert_eq!(
        records.imported_types,
        vec![ident("Error"), ident("Warning")]
    );
    assert_eq!(records.associated_types, vec![ident("Report")]);
}
