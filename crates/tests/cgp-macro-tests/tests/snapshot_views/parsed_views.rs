//! The parsing of a snapshot's binding with and without a view.

use cgp_macro_test_util_lib::types::{MacroSnapshot, SnapshotView};
use quote::quote;

// Property: `MacroSnapshot` parses `name(output)` without a view, and
//   `name(output, only: [p, …])` with the prefixes in the order written.
// Inputs: both forms, the view with two prefixes and a trailing comma.
#[test]
fn parses_the_binding_with_and_without_a_view() {
    let whole: MacroSnapshot = syn::parse2(quote!(expand(output) { check(output) })).unwrap();
    assert_eq!(whole.arg_ident, "output");
    assert!(whole.view.is_none(), "a binding alone has no view");

    let viewed: MacroSnapshot = syn::parse2(quote! {
        expand(output, only: ["__CgpDispatch", "UseDispatch",]) { check(output) }
    })
    .unwrap();
    assert_eq!(viewed.arg_ident, "output");
    assert_eq!(
        viewed.view,
        Some(SnapshotView {
            prefixes: vec!["__CgpDispatch".to_owned(), "UseDispatch".to_owned()],
        })
    );
}

// Property: a binding whose second part is not a view is rejected.
// Inputs: a second identifier in place of `only: [...]`.
#[test]
fn rejects_a_binding_with_another_second_part() {
    let result: syn::Result<MacroSnapshot> =
        syn::parse2(quote!(expand(output, other) { check(output) }));
    assert!(result.is_err(), "only `only: [...]` may follow the binding");
}
