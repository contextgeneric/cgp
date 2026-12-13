//! `Self` in a module type's body names the context: a type that holds no abstract type takes the
//! context through `PhantomData<Self>`, a type that holds such a type takes it too, and a unit
//! struct of a generic module becomes a tuple struct over `PhantomData`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_module]
#[generics(T)]
pub mod slots {
    use core::marker::PhantomData;

    /// A slot that names the context through `Self`.
    pub struct Slot {
        pub value: T,
        pub context: PhantomData<Self>,
    }

    /// A pair of slots, which reaches the context through `Slot`.
    pub struct Pair {
        pub first: Slot,
        pub second: Slot,
    }

    /// A marker, a tuple struct since every type of the module takes the context and `T`.
    pub struct Marker(pub PhantomData<(Self, T)>);

    /// Fills a slot.
    pub fn slot(value: T) -> Slot {
        Slot {
            value,
            context: PhantomData,
        }
    }

    /// Pairs two values.
    pub fn pair(first: T, second: T) -> Pair {
        Pair {
            first: Slot {
                value: first,
                context: PhantomData,
            },
            second: Slot {
                value: second,
                context: PhantomData,
            },
        }
    }

    /// Makes a marker.
    pub fn marker() -> Marker {
        Marker(PhantomData)
    }
}

pub struct App;

// Property: for all contexts C and T, `Slot<C, T>`, `Pair<C, T>`, and `Marker<C, T>` are the
//   module trait's types, built by its functions, as the module-generics design's "Which types
//   capture" gives a type that names `Self`, one that reaches it through another type, and a type
//   of a generic module that mentions only `Self` and `T`.
// Relies on: `capture_module_generics` and the hidden items' `__Context__`, which the
//   `module_types` target checks.
// Reaches: `App` implements no abstract type, so each alias's `Context` comes from `Self` alone,
//   and naming the aliases with `App` checks it.
#[test]
fn self_gives_each_type_the_context() {
    let slot: Slot<App, u8> = <App as Slots<u8>>::slot(1);
    assert_eq!(slot.value, 1);

    let pair: Pair<App, u8> = <App as Slots<u8>>::pair(2, 3);
    assert_eq!((pair.first.value, pair.second.value), (2, 3));

    // A tuple pattern cannot go through an alias (`E0532`), so the marker is read by its field.
    let marker: Marker<App, u8> = <App as Slots<u8>>::marker();
    assert_eq!(marker.0, PhantomData);
}
