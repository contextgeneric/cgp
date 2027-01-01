//! `#[builder(target => method)]` parses each target form into its field name or the record form.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/builder_functions.md.

use cgp_macro_core::types::attributes::{BuilderAttribute, BuilderTarget};
use cgp_macro_core::types::field::FieldName;
use quote::ToTokens;
use syn::{Attribute, parse_quote};

fn target(attribute: Attribute) -> (String, String) {
    let parsed = BuilderAttribute::parse_attribute(&attribute).unwrap();

    let target = match parsed.target {
        BuilderTarget::Record => "..".to_owned(),
        BuilderTarget::Field(FieldName::Ident(symbol)) => format!("ident {}", symbol.ident),
        BuilderTarget::Field(FieldName::Index(index)) => format!("index {}", index.index),
    };

    (target, parsed.method.to_token_stream().to_string())
}

// Property: a named field, a raw identifier, a tuple index, and `..` each parse to their target,
//   with the method after `=>`; a raw identifier takes the field's logical name, as the derives
//   tag it.
#[test]
fn builder_attribute_parses_each_target_form() {
    assert_eq!(
        target(parse_quote!(#[builder(config => build_config)])),
        ("ident config".to_owned(), "build_config".to_owned()),
    );
    assert_eq!(
        target(parse_quote!(#[builder(r#type => build_type)])),
        ("ident type".to_owned(), "build_type".to_owned()),
    );
    assert_eq!(
        target(parse_quote!(#[builder(0 => build_first)])),
        ("index 0".to_owned(), "build_first".to_owned()),
    );
    assert_eq!(
        target(parse_quote!(#[builder(.. => build_storage)])),
        ("..".to_owned(), "build_storage".to_owned()),
    );
}
