//! An `#[implicit]` argument whose type comes from a `macro_rules!` fragment, stands in
//! parentheses, or names `Option` or `MRef` by a path reads its field as the plain type does.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md.

#![allow(unused_parens)]

use cgp::prelude::*;

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub items: Vec<u8>,
    pub nickname: Option<String>,
}

macro_rules! read_length {
    ($function:ident, $field:ident, $whole:ty) => {
        #[cgp_fn]
        fn $function(&self, #[implicit] $field: $whole) -> usize {
            $field.len()
        }
    };
}

macro_rules! read_borrowed_length {
    ($function:ident, $field:ident, $referent:ty) => {
        #[cgp_fn]
        fn $function(&self, #[implicit] $field: &$referent) -> usize {
            $field.len()
        }
    };
}

read_length!(whole_str, name, &str);
read_borrowed_length!(borrowed_str, name, str);
read_borrowed_length!(borrowed_slice, items, [u8]);

macro_rules! read_optional {
    ($function:ident, $whole:ty) => {
        #[cgp_fn]
        fn $function(&self, #[implicit] nickname: $whole) -> bool {
            nickname.is_some()
        }
    };
}

read_optional!(optional_str, Option<&str>);

#[cgp_fn]
fn in_parentheses(&self, #[implicit] name: (&str)) -> usize {
    name.len()
}

#[cgp_fn]
fn by_path(
    &self,
    #[implicit] nickname: core::option::Option<&str>,
    #[implicit] name: cgp::core::field::types::MRef<'_, String>,
) -> usize {
    nickname.map_or(0, str::len) + name.len()
}

// Property: each spelling reads the field that the plain type names.
// Relies on: `parse_field_type_with`, whose own tests cover every form of a read.
#[test]
fn each_spelling_reads_its_field() {
    let app = App {
        name: "Alice".to_owned(),
        items: vec![1, 2],
        nickname: Some("Al".to_owned()),
    };

    assert_eq!(app.whole_str(), 5);
    assert_eq!(app.borrowed_str(), 5);
    assert_eq!(app.borrowed_slice(), 2);
    assert!(app.optional_str());
    assert_eq!(app.in_parentheses(), 5);
    assert_eq!(app.by_path(), 7);
}
