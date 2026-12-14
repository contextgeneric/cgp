//! `self: &Self` means `&self` but is written as a typed receiver, which the first version
//! rejects, with a message that names `&self` as the form to write.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp_macro_core::types::attributes::check_dyn_component;
use quote::quote;
use syn::ItemTrait;

// Concern: `self: &Self` has the same meaning as `&self`, so a user may expect it to pass, while
//   the author's decision *Receivers* rejects every typed receiver.
// Handled: `check_dyn_method` rejects a receiver written with a type, and its message names
//   `&self`, the form to write instead.
// Property: the property of `check_dyn_component`, for the typed receiver `self: &Self`.
#[test]
fn a_typed_ref_receiver_is_rejected_with_a_message_naming_ref_self() {
    let consumer_trait: ItemTrait = syn::parse2(quote! {
        pub trait CanM {
            fn m(self: &Self);
        }
    })
    .unwrap();

    let error = check_dyn_component(&consumer_trait).expect_err("`self: &Self` is rejected");

    assert!(
        error.to_string().contains("`&self`"),
        "the message names `&self`: {error}"
    );
}
