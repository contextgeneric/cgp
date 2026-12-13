//! Inferred parameters follow `order`, which lists the aliases before the `#[generics]` parameters,
//! and leave out what the module does not declare.

use cgp_macro_core::types::cgp_module::infer_module_type_params;

use super::{ident, mentions};

// Property: the postcondition of `infer_module_type_params`, for the cases the exhaustive check's
//   domain lacks: a `#[generics]` parameter after the aliases in `order`, a type's own parameter
//   that `order` does not hold, and a mention of a type outside the module's types.
#[test]
fn inference_orders_generics_after_aliases_and_ignores_undeclared_names() {
    let order = [ident("Currency"), ident("Quantity"), ident("T")];
    let graph = [
        // `Tagged<U>` names its own parameter `U`, which is not the module's.
        mentions("Tagged", &["T", "Quantity", "U"], &[]),
        // `Outer` names `Tagged` and `Missing`, which the module does not declare.
        mentions("Outer", &["Currency"], &["Tagged", "Missing"]),
        mentions("Plain", &[], &["Missing"]),
    ];

    let inferred = infer_module_type_params(&graph, &order);

    assert_eq!(inferred[&ident("Tagged")], [ident("Quantity"), ident("T")]);
    assert_eq!(
        inferred[&ident("Outer")],
        [ident("Currency"), ident("Quantity"), ident("T")],
        "an alias before a #[generics] parameter, whatever the mention order"
    );
    assert!(
        inferred[&ident("Plain")].is_empty(),
        "an undeclared type adds nothing"
    );
}
