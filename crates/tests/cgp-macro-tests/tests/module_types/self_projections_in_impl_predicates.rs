//! An implicit argument's bound, built after the function rewrite, names each module type through
//! its alias.

use cgp_macro_core::types::cgp_module::RewriteModuleTypes;
use syn::visit_mut::VisitMut;
use syn::{Item, WherePredicate, parse_quote};

use super::{module_names, text};

// Concern: an implicit argument of a module type keeps the function rewrite's `&Self::Amount` in
//   its `let` binding, so the `HasField` bound built from the same type names `Self::Amount`, which
//   overflows (`E0275`, the design report's probe p25); the rewrite of a bare `Amount` does not see
//   it, and a private type's `Mismatch<Self>` must not gain a second `Self`.
// Handled: `RewriteModuleTypes::in_lowered_impl_bounds` turns each `Self::T` of a `pub` module type
//   into the alias over `Self`, or into `T` without parameters, and leaves bare paths as written.
// Property: for all `pub` module types `T`, `RewriteModuleTypes::in_lowered_impl_bounds` turns
//   `Self::T<args>` into `T<Self, args>` when `T` has parameters and `T<args>` when it has none,
//   and leaves every other type as written.
// Inputs: the bound forms the function rewrite leaves in an implicit argument's type: a `pub` type
//   with parameters, a generic one nested in another, a private type's alias over `Self`, a `pub`
//   type without parameters, and a projection that names no module type; the expected bound comes
//   from the design report's rule that the impls' predicates name the alias over `Self`.
#[test]
fn self_projections_become_aliases_over_self() {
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
            ("Mismatch", currency),
            ("Marker", &[]),
        ],
    );

    let mut predicate: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("limit"), Value = Self::Amount>
            + HasField<Symbol!("tag"), Value = Self::Tagged<Self::Amount>>
            + HasField<Symbol!("mismatch"), Value = Mismatch<Self>>
            + HasField<Symbol!("marker"), Value = Self::Marker>
            + HasField<Symbol!("error"), Value = Self::Error>
    };

    RewriteModuleTypes::in_lowered_impl_bounds(&names).visit_where_predicate_mut(&mut predicate);

    let expected: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("limit"), Value = Amount<Self>>
            + HasField<Symbol!("tag"), Value = Tagged<Self, Amount<Self>>>
            + HasField<Symbol!("mismatch"), Value = Mismatch<Self>>
            + HasField<Symbol!("marker"), Value = Marker>
            + HasField<Symbol!("error"), Value = Self::Error>
    };

    assert_eq!(text(predicate), text(expected));
}
