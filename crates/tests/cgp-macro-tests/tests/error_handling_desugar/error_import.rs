//! `add_error_import` adds the error import only when the item lacks one, so an explicit import of
//! the error type, pinned or aliased, works beside `#[handle_error]`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes, add_error_import};
use quote::ToTokens;
use syn::parse_str;

/// A spec as `Trait.Type` text, with each alias and any `in Context`, which is all the import check
/// reads.
fn render(spec: &UseTypeAttribute) -> String {
    let context = spec.context_type.to_token_stream().to_string();
    let context = if context == "Self" {
        String::new()
    } else {
        format!(" in {context}")
    };
    let idents: Vec<String> = spec
        .type_idents
        .iter()
        .map(|ident| match &ident.as_alias {
            Some(alias) => format!("{} as {alias}", ident.type_ident),
            None => ident.type_ident.to_string(),
        })
        .collect();
    format!(
        "{}.{}{context}",
        spec.trait_path.path.to_token_stream(),
        idents.join(", ")
    )
}

fn parse_specs(specs: &[&str]) -> Vec<UseTypeAttribute> {
    specs
        .iter()
        .map(|spec| parse_str::<UseTypeAttribute>(spec).unwrap())
        .collect()
}

/// The import `#[handle_error]` adds, as `render` prints it.
const ADDED: &str = ":: cgp :: macro_prelude :: HasErrorType.Error";

// Property: the postcondition of `add_error_import`: the import is added exactly when no spec
// imports `Error` from `HasErrorType` for `Self`, under any alias, and no spec uses the alias
// `Error`; the other specs stay as they were.
// Concern: the attribute once added its import unconditionally, so an explicit
// `#[use_type(HasErrorType.Error)]` beside it failed as a duplicate alias.
// Handled: `add_error_import` adds the import only when no spec imports `Error` from
// `HasErrorType` for `Self` or takes the alias `Error`.
// Concern: an earlier draft of the check counted another context's error, imported with
// `in Context`, as the item's own, and did not add an import for `Self`.
// Handled: the check counts an import from `HasErrorType` as the item's own only when the spec's
// context type is `Self`.
#[test]
fn error_import_is_added_exactly_when_absent() {
    let cases: &[(&[&str], bool)] = &[
        // Absent: an empty import list, and an unrelated import.
        (&[], true),
        (&["HasNameType.Name"], true),
        // Present: the plain import, a path to the trait, a pinned one, and an aliased one.
        (&["HasErrorType.Error"], false),
        (&["cgp::prelude::HasErrorType.Error"], false),
        (&["HasErrorType.{Error = String}"], false),
        (&["HasErrorType.Error as AppError"], false),
        // Present: another import already takes the name `Error`.
        (&["HasFailureType.Failure as Error"], false),
        // Absent: another trait's type named `Error`, under another alias.
        (&["HasOtherType.Error as OtherError"], true),
        // Absent: another context's error type, under another alias.
        (&["HasErrorType.Error as OtherError in Other"], true),
    ];

    for (specs, added) in cases {
        let mut use_type = UseTypeAttributes {
            attributes: parse_specs(specs),
        };
        add_error_import(&mut use_type).unwrap();
        let after: Vec<String> = use_type.attributes.iter().map(render).collect();

        let mut expected: Vec<String> = parse_specs(specs).iter().map(render).collect();
        if *added {
            expected.push(ADDED.to_owned());
        }
        assert_eq!(after, expected, "add_error_import on {specs:?}");
    }
}
