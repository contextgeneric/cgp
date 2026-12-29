//! A pointer to a context reads the context's fields: `HasField` through `Deref`, and `HasFieldMut`
//! through `DerefMut`.
//!
//! See cgp-knowledge-base/cgp/reference/traits/has_field.md.

use std::ops::Deref;
use std::sync::{Arc, Mutex, RwLock};

use cgp::core::field::traits::{HasField, HasFieldMut};
use cgp::prelude::*;

#[derive(HasField)]
pub struct Request<'a> {
    pub user: &'a str,
}

pub struct Shared<T>(pub T);

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn user_of<'a, C>(context: &C) -> &'a str
where
    C: HasField<Symbol!("user"), Value = &'a str>,
{
    context.get_field(PhantomData)
}

// Property: for each pointer to a context, also one that holds a borrow of any length, a shared
// read gives the field that a read on the context gives.
// Concern: the target of the pointer is not `'static`, so an inferred lifetime could demand that.
// Handled: the blanket impl passes the read as a closure over every lifetime.
#[test]
fn a_shared_read_goes_through_each_pointer() {
    let name = "Alice".to_owned();
    let request = || Request { user: &name };

    assert_eq!(user_of(&request()), "Alice");
    assert_eq!(user_of(&Box::new(request())), "Alice");
    assert_eq!(user_of(&Arc::new(request())), "Alice");
    assert_eq!(user_of(&Shared(request())), "Alice");
    assert_eq!(user_of(&&request()), "Alice");
    assert_eq!(user_of(&Shared(Box::new(request()))), "Alice");
    assert_eq!(user_of(&RwLock::new(request()).read().unwrap()), "Alice");
}

#[derive(HasField)]
pub struct Counter {
    pub count: u32,
}

fn increment<C>(context: &mut C)
where
    C: HasFieldMut<Symbol!("count"), Value = u32>,
{
    *context.get_field_mut(PhantomData) += 1;
}

// Property: for each mutable pointer to a context without a borrow, a mutable read changes the
// field of the context.
#[test]
fn a_mutable_read_goes_through_each_pointer() {
    let mut counter = Box::new(Counter { count: 1 });
    increment(&mut counter);
    increment(&mut &mut *counter);
    assert_eq!(counter.count, 3);

    let counter = Mutex::new(Counter { count: 1 });
    increment(&mut counter.lock().unwrap());
    assert_eq!(counter.lock().unwrap().count, 2);
}
