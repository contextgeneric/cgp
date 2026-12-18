//! Concern: a getter trait's owned return could call a `Copy` type's
//! hand-written `Clone` impl and return a different value.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_auto_getter.md.

use cgp::prelude::*;

#[derive(Copy, Debug, PartialEq)]
pub struct Value(pub u32);

#[allow(clippy::non_canonical_clone_impl)]
impl Clone for Value {
    fn clone(&self) -> Self {
        Value(self.0 + 100)
    }
}

#[cgp_auto_getter]
pub trait HasValue {
    fn value(&self) -> Value;
}

#[derive(HasField)]
pub struct App {
    pub value: Value,
}

// Concern: the getter trait's owned return could call `Clone::clone` and return
// `Value(101)`.
// Handled: the getter reads owned returns through `copy_value`, so it returns
// the stored value.
// Property: for all contexts with a `Copy` field whose `Clone` impl differs, a
// getter trait's owned return is the stored field value.
#[test]
fn getter_copies_owned_return_without_calling_clone() {
    let app = App { value: Value(1) };
    assert_eq!(app.value(), Value(1));
}
