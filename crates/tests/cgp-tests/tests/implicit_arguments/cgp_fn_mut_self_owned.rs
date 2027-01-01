//! `#[cgp_fn]` reading a bare owned `#[implicit]` argument under a `&mut self`
//! receiver.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md and
//! cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;

#[cgp_fn]
pub fn read_value(&mut self, #[implicit] value: u32) -> u32 {
    value
}

#[derive(HasField)]
pub struct App {
    pub value: u32,
}

// Concern: `CopyField::get_value` takes `&Context`, while the receiver is
// `&mut self`.
// Handled: `get_value(self, ...)` coerces `&mut Self` to `&Self`.
// Property: for all contexts with a `Copy` field, a bare owned read works under
// a `&mut self` receiver.
#[test]
fn bare_owned_read_under_mut_self() {
    let mut app = App { value: 7 };
    assert_eq!(app.read_value(), 7);
}
