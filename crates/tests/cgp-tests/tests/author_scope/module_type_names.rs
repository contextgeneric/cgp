//! A module's types may take the names of Rust's own items, of CGP's, and of what the expansion
//! derives from the module's name.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasItemType {
    type Item;
}

#[cgp_module]
#[use_type(HasItemType.Item)]
pub mod stores {
    use cgp::prelude::*;

    use super::HasItemType;

    #[derive(CgpData, Clone, Debug, PartialEq)]
    pub struct Result {
        pub item: Item,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct String {
        pub result: Result,
    }

    #[derive(CgpData, Clone, Debug, PartialEq)]
    pub enum Value {
        One(Item),
        Text(String),
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum Option {
        Some(Value),
        None,
    }

    // The private functions' trait is `__StoresPrivate`.
    #[derive(Clone, Debug, PartialEq)]
    pub struct StoresPrivate {
        pub option: Option,
    }

    pub fn store(item: Item) -> StoresPrivate {
        StoresPrivate {
            option: Option::Some(Self::text(item)),
        }
    }

    fn text(item: Item) -> Value {
        Value::Text(String {
            result: Result { item },
        })
    }
}

pub struct App;

delegate_components! {
    App {
        ItemTypeProviderComponent: UseType<u8>,
    }
}

// Property: the expansion and the derives mean Rust's items and not the module's types, so a value
//   that holds one type of each name is built, compared, and printed.
#[test]
fn module_types_named_like_other_items_work() {
    let stored = App::store(3);

    assert_eq!(stored.clone(), App::store(3));
    assert_ne!(stored, App::store(4));
    assert_eq!(
        format!("{stored:?}"),
        "StoresPrivate { option: Some(Text(String { result: Result { item: 3 } })) }"
    );
}
