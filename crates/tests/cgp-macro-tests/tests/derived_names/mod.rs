//! The names that the macros derive, over plain, raw, underscored, and non-ASCII names.

use cgp_macro_core::names::{
    assoc_helper_ident, assoc_type_param_ident, check_trait_ident, component_ident,
    dyn_dispatch_method_ident, dyn_dispatch_trait_ident, dyn_trait_ident, getter_provider_ident,
    inner_module_ident, key_module_ident, namespace_table_ident, partial_ident, partial_ref_ident,
    pascal_case_ident, private_key_module_ident, private_trait_ident, type_provider_ident,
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

/// The name of a key's module by its specification: one rule after the other, over the whole text.
fn model_of_key_module(name: &str) -> String {
    // 1. An underscore between a lowercase letter or a digit and a capital.
    let mut spaced = String::new();
    for letter in name.chars() {
        let after_word = spaced.ends_with(|last: char| last.is_lowercase() || last.is_numeric());
        if letter.is_uppercase() && after_word {
            spaced.push('_');
        }
        spaced.push(letter);
    }

    // 2. An underscore before the last capital of a run of them that a lowercase letter follows.
    let mut split = String::new();
    let mut rest = spaced.as_str();
    while let Some(start) = rest.find(char::is_uppercase) {
        let (before, from_run) = rest.split_at(start);
        let run_end = from_run
            .find(|letter: char| !letter.is_uppercase())
            .unwrap_or(from_run.len());
        let (run, after) = from_run.split_at(run_end);
        let (last, _) = run.char_indices().next_back().unwrap();

        split.push_str(before);
        split.push_str(&run[..last]);
        if last > 0 && after.starts_with(char::is_lowercase) {
            split.push('_');
        }
        split.push_str(&run[last..]);
        rest = after;
    }
    split.push_str(rest);

    // 3. Every letter in lowercase.
    split.to_lowercase()
}

// Property: for all names `n`, `key_module_ident(n)` is `model_of_key_module(n)`.
// Inputs: every identifier of 1 to 5 characters over two capitals, a lowercase letter, a digit,
//   and an underscore, so that each kind of character stands beside each other one.
#[test]
fn a_key_module_follows_the_three_rules_on_each_short_name() {
    let mut names = vec![String::new()];

    for _ in 0..5 {
        names = names
            .iter()
            .flat_map(|name| ['A', 'B', 'c', '1', '_'].map(|letter| format!("{name}{letter}")))
            .collect();

        let is_identifier = |name: &&String| !name.starts_with('1') && *name != "_";
        for name in names.iter().filter(is_identifier) {
            let module = key_module_ident(&ident(name)).unwrap();

            assert_eq!(module, model_of_key_module(name), "the module of `{name}`");
        }
    }
}

// Property: a provider trait gives the module name that the specification lists for it.
// Inputs: the specification's examples, a raw name, one with an underscore, and a non-ASCII one.
#[test]
fn a_key_module_is_named_after_its_provider_trait() {
    for (name, expected) in [
        ("ErrorTypeProvider", "error_type_provider"),
        ("ValueTypeAtProvider", "value_type_at_provider"),
        ("ProvideScalar", "provide_scalar"),
        ("HTTPTypeProvider", "http_type_provider"),
        ("Http2TypeProvider", "http2_type_provider"),
        ("r#ErrorTypeProvider", "error_type_provider"),
        ("Foo_Bar", "foo_bar"),
        ("ÉtéTypeProvider", "été_type_provider"),
    ] {
        check_name(key_module_ident(&ident(name)).unwrap(), expected);
    }
}

// Property: for all names `n` whose snake case is no identifier, `key_module_ident(n)` is an error
//   that names `n` and says what to do.
#[test]
fn a_key_module_refuses_a_provider_trait_that_gives_a_keyword() {
    for name in ["Move", "Type"] {
        let error = key_module_ident(&ident(name)).unwrap_err();

        assert_eq!(
            error.to_string(),
            format!("`{name}` gives no module name; give the provider trait another name")
        );
    }
}

// Property: for all names `n`, `private_key_module_ident(n)` is `__` and the snake case of `n`, and
//   is an identifier.
// Relies on: `a_key_module_follows_the_three_rules_on_each_short_name`, since both names take the
//   same conversion.
// Concern: the snake case of a trait's name can be a keyword, which the public module refuses.
// Handled: no keyword begins with two underscores.
#[test]
fn a_private_key_module_is_named_after_its_consumer_trait() {
    for (name, expected) in [
        ("HasErrorType", "__has_error_type"),
        ("HasHTTPType", "__has_http_type"),
        ("r#HasErrorType", "__has_error_type"),
        ("Move", "__move"),
        ("HasÉtéType", "__has_été_type"),
    ] {
        check_name(private_key_module_ident(&ident(name)), expected);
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
                dyn_dispatch_trait_ident(&name),
                format!("DynDispatch{plain}"),
            ),
            (dyn_dispatch_method_ident(&method), "dyn_move".to_owned()),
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
