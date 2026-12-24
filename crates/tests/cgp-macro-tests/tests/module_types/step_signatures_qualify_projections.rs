//! A builder step's signature names each module type through the module trait, since the step's
//! trait declares only its own `Output`.

use cgp_macro_core::types::cgp_module::QualifyModuleProjections;
use syn::visit_mut::VisitMut;
use syn::{Item, Signature, Type, parse_quote};

use super::{module_names, text};

// Property: for all `pub` module types `T`, `QualifyModuleProjections` turns `Self::T<args>` into
//   `<Self as Trait>::T<args>`, with its arguments qualified too, leaves every other type as
//   written, and sets `qualified` exactly when it rewrote a projection.
// Inputs: the forms the function rewrite leaves in a step's signature: a `pub` type without its
//   own parameters, a generic one nested in another, a private type's alias over `Self`, a
//   projection that names no module type, and a signature without module types; the expected
//   signature comes from the rule that a step names a module type through the module trait.
#[test]
fn step_signatures_name_module_types_through_the_trait() {
    let items: Vec<Item> = vec![
        parse_quote!(
            pub struct Amount {
                pub currency: Currency,
            }
        ),
        parse_quote!(
            pub struct Tagged<T> {
                pub currency: Currency,
                pub tag: T,
            }
        ),
        parse_quote!(
            struct Mismatch {
                expected: Currency,
            }
        ),
    ];
    let currency: &[&str] = &["Currency"];
    let (_, names) = module_names(
        &items,
        &[
            ("Amount", currency),
            ("Tagged", currency),
            ("Mismatch", currency),
        ],
    );
    let module_trait: Type = parse_quote!(Transfers<T>);

    let mut sig: Signature = parse_quote! {
        fn transfer(
            &self,
            amount: Self::Amount,
            tagged: &Self::Tagged<Self::Amount>,
            mismatch: Mismatch<Self>,
            error: Self::Error,
        ) -> Self::Amount
    };
    let mut qualify = QualifyModuleProjections {
        names: &names,
        module_trait: &module_trait,
        qualified: false,
    };
    qualify.visit_signature_mut(&mut sig);

    let expected: Signature = parse_quote! {
        fn transfer(
            &self,
            amount: <Self as Transfers<T>>::Amount,
            tagged: &<Self as Transfers<T>>::Tagged<<Self as Transfers<T>>::Amount>,
            mismatch: Mismatch<Self>,
            error: Self::Error,
        ) -> <Self as Transfers<T>>::Amount
    };

    assert_eq!(text(sig), text(expected));
    assert!(qualify.qualified, "a rewritten projection sets `qualified`");

    let mut plain: Signature = parse_quote!(fn count(&self, mismatch: Mismatch<Self>) -> u32);
    let mut qualify = QualifyModuleProjections {
        names: &names,
        module_trait: &module_trait,
        qualified: false,
    };
    qualify.visit_signature_mut(&mut plain);

    assert!(
        !qualify.qualified,
        "a signature without projections leaves `qualified` unset"
    );
}
