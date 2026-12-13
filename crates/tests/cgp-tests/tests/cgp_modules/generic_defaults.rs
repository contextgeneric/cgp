//! A `#[generics]` parameter with a default keeps it on both traits and on the module types'
//! aliases, and leaves it off both impls, which reject a default.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
#[generics(T: Clone = u8)]
pub mod boxes {
    use core::marker::PhantomData;

    /// An item in a box, which names the context through `Self`.
    pub struct Boxed {
        pub item: T,
        pub context: PhantomData<Self>,
    }

    /// Boxes a copy of an item.
    pub fn boxed(item: &T) -> Boxed {
        Boxed {
            item: item.clone(),
            context: PhantomData,
        }
    }
}

pub struct App;

// Concern: the impls repeat the traits' generics, and an impl rejects a default ("defaults for
//   generic parameters are not allowed here").
// Handled: the impls take the generics without their defaults.
// Property: the trait's and the alias's default arguments name the same types as the explicit
//   ones.
// Reaches: `<App as Boxes>` and `Boxed<App>` name the trait and the alias through their defaults,
//   and `Boxes<u16>` and `Boxed<App, u16>` override them.
#[test]
fn generic_default_stays_on_the_traits_and_the_aliases() {
    let boxed: Boxed<App> = <App as Boxes>::boxed(&4);
    assert_eq!(boxed.item, 4u8);

    let boxed: Boxed<App, u16> = <App as Boxes<u16>>::boxed(&5);
    assert_eq!(boxed.item, 5);
}
