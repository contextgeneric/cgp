//! The names that the macros derive, over plain, raw, underscored, and non-ASCII names.

use cgp_macro_core::names::{
    assoc_helper_ident, assoc_type_param_ident, check_trait_ident, component_ident,
    dyn_trait_ident, getter_provider_ident, inner_module_ident, namespace_table_ident,
    partial_ident, partial_ref_ident, pascal_case_ident, private_trait_ident, type_provider_ident,
    walk_trait_ident,
};
use syn::{Ident, parse_str};

fn ident(name: &str) -> Ident {
    parse_str(name).unwrap()
}

/// Checks that `name` gives `expected`, which has to be an identifier.
#[track_caller]
fn check_name(name: Ident, expected: &str) {
    assert_eq!(name, expected);
    assert!(
        parse_str::<Ident>(expected).is_ok(),
        "`{expected}` is an identifier"
    );
}

// Property: for all names `n`, `pascal_case_ident(n)` is `n` without `r#` and underscores, with the
//   first letter of each word as a capital.
#[test]
fn pascal_case_names_an_item_after_each_kind_of_name() {
    for (name, expected) in [
        ("rectangle_area", "RectangleArea"),
        ("_private__name_", "PrivateName"),
        ("AlreadyPascal", "AlreadyPascal"),
        ("add2", "Add2"),
        ("r#type", "Type"),
        ("r#try_move", "TryMove"),
        ("été_doux", "ÉtéDoux"),
        ("面积", "面积"),
    ] {
        check_name(
            pascal_case_ident(&ident(name), "name the trait").unwrap(),
            expected,
        );
    }
}

// Property: for all names `n` whose PascalCase form is no identifier, `pascal_case_ident(n)` is an
//   error that names `n` and ends with what to do.
// Inputs: a name that starts with a digit once its underscores are gone, one that has only
//   underscores, and one whose form is a keyword.
#[test]
fn pascal_case_refuses_a_name_that_gives_none() {
    for name in ["_2d", "__", "self_"] {
        let error = pascal_case_ident(&ident(name), "name the trait").unwrap_err();

        assert_eq!(
            error.to_string(),
            format!("`{name}` gives no name in PascalCase; name the trait")
        );
    }
}

// Property: for all names `n`, a name that a macro builds around `n` holds `n` without `r#`, and
//   is an identifier.
// Concern: `r#` stands only at the start of an identifier, so a name built from the text of a raw
//   one is none.
#[test]
fn a_name_built_around_another_drops_its_raw_prefix() {
    for (name, plain) in [("Shape", "Shape"), ("r#type", "type"), ("Été", "Été")] {
        let name = ident(name);
        let method = ident("r#move");

        for (derived, expected) in [
            (component_ident(&name), format!("{plain}Component")),
            (type_provider_ident(&name), format!("{plain}TypeProvider")),
            (dyn_trait_ident(&name), format!("Dyn{plain}")),
            (
                check_trait_ident("__Check", &name),
                format!("__Check{plain}"),
            ),
            (namespace_table_ident(&name), format!("__{plain}Components")),
            (partial_ident(&name), format!("__Partial{plain}")),
            (partial_ref_ident(&name), format!("__PartialRef{plain}")),
            (inner_module_ident(&name), format!("{plain}_types")),
            (private_trait_ident(&name), format!("__{plain}Private")),
            (assoc_type_param_ident(&name), format!("__{plain}Type__")),
            (
                walk_trait_ident(&name, &method),
                format!("__CgpDispatchWalk__{plain}__move"),
            ),
            (
                assoc_helper_ident(&name, &method),
                format!("__CgpDispatchType__{plain}__move"),
            ),
        ] {
            check_name(derived, &expected);
        }
    }
}

// Property: for all `X` that do not start with a lowercase letter, `getter_provider_ident` gives
//   `XGetter` for the trait `HasX`, also for a raw name, and it gives nothing for any other name.
// Inputs: an `X` that starts with a capital letter, an underscore, and a letter without a case;
//   then `Has` alone, an `X` that is no identifier, two words that begin with `Has`, and a name
//   without it.
#[test]
fn a_getter_takes_its_name_from_a_has_trait_alone() {
    for (name, expected) in [
        ("HasWidth", "WidthGetter"),
        ("r#HasWidth", "WidthGetter"),
        ("HasÉté", "ÉtéGetter"),
        ("Has_name", "_nameGetter"),
        ("Has面积", "面积Getter"),
    ] {
        check_name(getter_provider_ident(&ident(name)).unwrap(), expected);
    }

    for name in ["Has", "Has2dView", "Hashes", "Hasélan", "CanGetWidth"] {
        assert_eq!(getter_provider_ident(&ident(name)), None, "`{name}`");
    }
}
