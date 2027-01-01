//! Concern: a `Copy` type whose hand-written `Clone` impl returns a different
//! value could make an owned read change the value.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;

#[derive(Copy, Debug, PartialEq)]
pub struct Value(pub u32);

#[allow(clippy::non_canonical_clone_impl)]
impl Clone for Value {
    fn clone(&self) -> Self {
        Value(self.0 + 100)
    }
}

#[cgp_fn]
pub fn read_value(&self, #[implicit] value: Value) -> Value {
    value
}

#[derive(HasField)]
pub struct App {
    pub value: Value,
}

// Concern: `CopyField` could call `Clone::clone` and return `Value(101)`.
// Handled: `CopyField` calls `copy_value`, so the read copies the stored value.
// Property: for all contexts with a `Copy` field whose `Clone` impl differs, a
// bare owned read returns the stored field value.
#[test]
fn bare_owned_read_copies_without_calling_clone() {
    let app = App { value: Value(1) };
    assert_eq!(app.read_value(), Value(1));
}
