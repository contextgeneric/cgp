//! A `type Key = Type;` statement in a table with parameters, and in one that `new` declares.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_type]
pub trait HasItemType {
    type Item;
}

use item_type_provider::Item;

pub struct Queue<T>(pub PhantomData<T>);

delegate_components! {
    <T> Queue<T> {
        type Item = Vec<T>;
    }
}

// Property: a statement in a table with a parameter binds a type that may use the parameter.
#[test]
fn a_statement_may_use_the_parameters_of_the_table() {
    pub fn has_item<C: HasItemType<Item = Vec<T>>, T>() {}

    has_item::<Queue<u8>, u8>();
}

delegate_components! {
    new AppTypes {
        type Item = u32;
    }
}

pub struct App;

delegate_components! {
    App {
        ItemTypeProviderComponent: AppTypes,
    }
}

// Property: a context gets the type that a statement binds in the table it delegates to.
#[test]
fn a_context_gets_a_type_from_the_table_that_it_delegates_to() {
    pub fn has_item<C: HasItemType<Item = u32>>() {}

    has_item::<App>();
}
