//! A builder step names each module type through the module trait, in its signature and in the
//! predicates that it repeats, since the step's trait declares only its own `Output`.

use cgp_macro_core::types::cgp_module::RewriteModuleTypes;
use syn::visit_mut::VisitMut;
use syn::{Item, Signature, Type, WherePredicate, parse_quote};

use super::{module_names, text};

// Property: for all `pub` module types `T`, `RewriteModuleTypes::in_step_signatures` turns
//   `Self::T<args>` into `<Self as Trait>::T<args>`, with its arguments qualified too, leaves every
//   other type as written, and sets `rewritten` exactly when it rewrote a projection.
// Inputs: the forms the function rewrite leaves in a step's signature: a `pub` type without its
//   own parameters, a generic one nested in another, a private type's alias over `Self`, a
//   projection that names no module type, a signature without module types, and a predicate with a
//   module type as its subject and in its bound; the expected forms come from the rule that a step
//   names a module type through the module trait.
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
    let mut qualify = RewriteModuleTypes::in_step_signatures(&names, &module_trait);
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
    assert!(qualify.rewritten, "a rewritten projection sets `rewritten`");

    let mut predicate: WherePredicate =
        parse_quote!(Vec<Self::Amount>: PartialEq<Self::Tagged<u8>>);
    RewriteModuleTypes::in_step_signatures(&names, &module_trait)
        .visit_where_predicate_mut(&mut predicate);

    let expected: WherePredicate = parse_quote! {
        Vec<<Self as Transfers<T>>::Amount>: PartialEq<<Self as Transfers<T>>::Tagged<u8>>
    };
    assert_eq!(text(predicate), text(expected));

    let mut plain: Signature = parse_quote!(fn count(&self, mismatch: Mismatch<Self>) -> u32);
    let mut qualify = RewriteModuleTypes::in_step_signatures(&names, &module_trait);
    qualify.visit_signature_mut(&mut plain);

    assert!(
        !qualify.rewritten,
        "a signature without projections leaves `rewritten` unset"
    );
}
