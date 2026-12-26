//! The test of `parse_implicit_attr`, which reads the getter and the source of an `#[implicit]`
//! attribute.

use cgp_macro_core::functions::{ImplicitAttr, parse_implicit_attr};
use syn::parse::Parser;
use syn::{Attribute, Ident, Type};

fn parse(attribute: &str) -> syn::Result<Option<ImplicitAttr>> {
    let attributes = Attribute::parse_outer
        .parse_str(attribute)
        .unwrap_or_else(|error| panic!("parsing `{attribute}` failed: {error}"));
    parse_implicit_attr(&attributes[0])
}

/// Each accepted form, with its getter and its source.
const ACCEPTED: &[(&str, Option<&str>, Option<&str>)] = &[
    ("#[implicit]", None, None),
    ("#[implicit(CloneField)]", Some("CloneField"), None),
    ("#[implicit(in foo)]", None, Some("foo")),
    (
        "#[implicit(CloneField in foo)]",
        Some("CloneField"),
        Some("foo"),
    ),
    (
        "#[implicit(CloneField<UseField<Index<0>>> in foo)]",
        Some("CloneField<UseField<Index<0>>>"),
        Some("foo"),
    ),
];

const REJECTED: &[&str] = &[
    "#[implicit()]",
    "#[implicit = x]",
    "#[implicit(in)]",
    "#[implicit(in foo bar)]",
    "#[implicit(in foo.bar)]",
    "#[implicit(in Self::foo)]",
    "#[implicit(in self)]",
    "#[implicit(foo in)]",
    "#[implicit(CloneField in)]",
    "#[implicit(CloneField, UseField)]",
    "#[implicit(CloneField, in foo)]",
];

// Property: the postcondition of parse_implicit_attr on each accepted form. A getter type stops at
//   the reserved word `in`, also after its generic arguments.
#[test]
fn an_attribute_gives_its_getter_and_its_source() {
    for (attribute, getter, source) in ACCEPTED {
        let expected = ImplicitAttr {
            getter: getter.map(|getter| syn::parse_str::<Type>(getter).unwrap()),
            source: source.map(|source| syn::parse_str::<Ident>(source).unwrap()),
        };

        assert_eq!(
            parse(attribute).unwrap_or_else(|error| panic!("`{attribute}` is rejected: {error}")),
            Some(expected),
            "the parts of `{attribute}`",
        );
    }
}

// Property: the postcondition of parse_implicit_attr on malformed forms, and on another attribute.
#[test]
fn a_malformed_attribute_is_rejected() {
    for attribute in REJECTED {
        assert!(parse(attribute).is_err(), "`{attribute}` is malformed");
    }

    assert_eq!(parse("#[doc(in foo)]").unwrap(), None);
}
