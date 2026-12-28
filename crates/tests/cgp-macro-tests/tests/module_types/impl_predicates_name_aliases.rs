//! A predicate the user writes for the impls names each module type through its alias.

use cgp_macro_core::types::cgp_module::RewriteModuleTypes;
use syn::visit_mut::VisitMut;
use syn::{Item, WherePredicate, parse_quote};

use super::{module_names, text};

// Concern: a module type in an impl predicate written as `Self::Amount` makes the impl depend on
//   itself and overflows (`E0275`, the design report's probe p25), so an
//   `#[extend_where]` predicate must not take the function rewrite's form.
// Handled: `RewriteModuleTypes::in_impl_bounds` names the alias over `Self`.
// Property: for all module types `T`, `RewriteModuleTypes::in_impl_bounds` turns a bare `T<args>`
//   with parameters into `T<Self, args>`, after any lifetimes, and leaves a type without parameters
//   and any other type as written.
// Inputs: a bare type, a generic module type nested in a standard type with a type without
//   parameters in its bound, a lifetime that the inserted `Self` must follow, and a predicate that
//   names no module type; the expected predicates come from the design report's "Rewriting module
//   types", which gives the impls' predicates the alias over `Self`.
#[test]
fn user_predicates_name_the_alias_over_self() {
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
            pub struct View<'a> {
                pub currency: &'a Currency,
            }
        ),
        parse_quote!(
            pub struct Marker;
        ),
    ];
    let currency: &[&str] = &["Currency"];
    let (_, names) = module_names(
        &items,
        &[
            ("Amount", currency),
            ("Tagged", currency),
            ("View", currency),
            ("Marker", &[]),
        ],
    );

    let cases: Vec<(WherePredicate, WherePredicate)> = vec![
        (
            parse_quote!(Amount: Clone),
            parse_quote!(Amount<Self>: Clone),
        ),
        (
            parse_quote!(Vec<Tagged<Amount>>: Debug + PartialEq<Marker>),
            parse_quote!(Vec<Tagged<Self, Amount<Self>>>: Debug + PartialEq<Marker>),
        ),
        (
            parse_quote!(for<'a> View<'a>: Clone),
            parse_quote!(for<'a> View<'a, Self>: Clone),
        ),
        (
            parse_quote!(Self: HasField<Symbol!("x"), Value = Other>),
            parse_quote!(Self: HasField<Symbol!("x"), Value = Other>),
        ),
    ];

    for (mut predicate, expected) in cases {
        let written = text(&predicate);
        RewriteModuleTypes::in_impl_bounds(&names).visit_where_predicate_mut(&mut predicate);
        assert_eq!(text(predicate), text(expected), "the rewrite of {written}");
    }
}
