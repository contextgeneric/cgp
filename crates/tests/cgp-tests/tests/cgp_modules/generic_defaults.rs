//! A `#[generics]` parameter with a default keeps it on both traits and leaves it off both impls,
//! which reject a default.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
#[generics(T: Clone = u8)]
pub mod boxes {
    /// An item in a box.
    pub struct Boxed {
        pub item: T,
    }

    /// Boxes a copy of an item.
    pub fn boxed(item: &T) -> Boxed {
        Boxed { item: item.clone() }
    }
}

pub struct App;

// Concern: the impls repeat the traits' generics, and an impl rejects a default ("defaults for
//   generic parameters are not allowed here").
// Handled: the impls take the generics without their defaults.
// Property: the trait's default argument names the same trait as the explicit one.
// Reaches: `<App as Boxes>` names the trait through its default, and `Boxes<u16>` overrides it.
#[test]
fn generic_default_stays_on_the_traits() {
    let boxed: Boxed<u8> = <App as Boxes>::boxed(&4);
    assert_eq!(boxed.item, 4);

    let boxed: Boxed<u16> = <App as Boxes<u16>>::boxed(&5);
    assert_eq!(boxed.item, 5);
}
