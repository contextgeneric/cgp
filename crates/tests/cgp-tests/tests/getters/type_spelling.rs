//! A getter whose return type comes from a `macro_rules!` fragment, stands in parentheses, or names
//! `Option` by a path reads its field as the plain type does.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_getter.md.

#![allow(unused_parens)]

use cgp::core::field::impls::UseField;
use cgp::prelude::*;

macro_rules! auto_getter {
    ($name:ident, $method:ident, $return:ty) => {
        #[cgp_auto_getter]
        pub trait $name {
            fn $method(&self) -> $return;
        }
    };
}

auto_getter!(HasName, name, &str);
auto_getter!(HasNickname, nickname, Option<&str>);

macro_rules! borrowing_getter {
    ($name:ident, $method:ident, $referent:ty) => {
        #[cgp_getter]
        pub trait $name {
            fn $method(&self) -> &$referent;
        }
    };
}

borrowing_getter!(HasTitle, title, str);

#[cgp_auto_getter]
pub trait HasItems {
    fn items(&self) -> &([u8]);
}

// A module without Rust's prelude, where the bare `Option` is not in scope.
pub mod by_path {
    #![no_implicit_prelude]

    use ::cgp::prelude::cgp_auto_getter;

    #[cgp_auto_getter]
    pub trait HasAge {
        fn age(&self) -> ::core::option::Option<&u8>;
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub nickname: Option<String>,
    pub items: Vec<u8>,
    pub age: Option<u8>,
}

delegate_components! {
    App {
        TitleGetterComponent: UseField<Symbol!("name")>,
    }
}

// Property: each spelling reads the field that the plain type names.
// Relies on: `parse_field_type_with`, whose own tests cover every form of a read.
#[test]
fn each_spelling_reads_its_field() {
    use by_path::HasAge;

    let app = App {
        name: "Alice".to_owned(),
        nickname: Some("Al".to_owned()),
        items: vec![1, 2],
        age: Some(30),
    };

    assert_eq!(app.name(), "Alice");
    assert_eq!(app.nickname(), Some("Al"));
    assert_eq!(app.title(), "Alice");
    assert_eq!(app.items(), [1, 2]);
    assert_eq!(app.age(), Some(&30));
}
