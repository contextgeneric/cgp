//! An open import of a hand-written trait's associated type that takes a lifetime, through the
//! trait's own alias.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md.

use core::marker::PhantomData;

use cgp::prelude::*;

/// A hand-written trait, not a module's, whose associated type takes a lifetime.
pub trait HasView {
    type View<'a>;
}

/// The struct the trait's type stands for.
pub struct ViewStruct<'a, Context> {
    pub items: &'a [u8],
    pub context: PhantomData<Context>,
}

/// The alias an open import pins to: the import's context, then the lifetime.
pub type View<'a, Context> = ViewStruct<'a, Context>;

/// Builds a view and reads it back through the opened name.
#[cgp_fn(ReadFirst)]
#[use_type(HasView.{open View<'static>})]
pub fn read_first(&self, items: &'static [u8]) -> Option<u8> {
    let view = View {
        items,
        context: PhantomData,
    };
    let View { items, .. } = view;
    items.first().copied()
}

pub struct App;

impl HasView for App {
    type View<'a> = View<'a, App>;
}

// Property: for all hand-written traits whose associated type `Name<'a>` has an alias taking the
//   context and that lifetime, `Trait.{open Name<'a>}` pins `Name<'a>` to the alias and lets the
//   item build and read the struct, as the author's answer gives: an open import can name a
//   hand-written trait's associated type, so the parser keeps a lifetime argument.
// Reaches: `App` implements the trait through the alias, so the pin holds and the body's struct
//   expression and pattern run.
#[test]
fn open_import_of_a_hand_written_type_takes_a_lifetime() {
    assert_eq!(App.read_first(&[7, 8]), Some(7), "the view's first item");
    assert_eq!(App.read_first(&[]), None, "an empty view has none");
}
