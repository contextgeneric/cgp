//! A private module type that names `Self` needs `where Self: Sized` on a function whose signature
//! names it, and nowhere else: a body that builds or reads it, or calls such a function, compiles
//! without the bound.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
pub mod holders {
    use core::marker::PhantomData;

    /// A private type that names the context.
    struct Holder {
        count: u8,
        context: PhantomData<Self>,
    }

    /// Builds a `Holder` in its body alone, so it needs no bound.
    pub fn count_of(count: u8) -> u8 {
        let holder: Holder = Holder {
            count,
            context: PhantomData,
        };
        Self::take(holder)
    }

    /// Takes a `Holder` in its signature, so it needs `Self: Sized`, which the trait's methods do
    /// not assume.
    fn take(holder: Holder) -> u8
    where
        Self: Sized,
    {
        holder.count
    }
}

pub struct App;

// Concern: the hidden item `__Holder<__Context__>` takes the context as a sized parameter, while a
//   trait's methods do not assume `Self: Sized`, so a signature that names `Holder` fails with
//   `E0277` (probe p49), and a function that builds one or calls such a function might seem to need
//   the bound too.
// Handled: the user writes `where Self: Sized` on `take`, whose signature names `Holder`;
//   `count_of` builds `Holder` and calls `take` in its body, which runs in the impl, where the
//   context is sized, so it compiles without the bound (p49's `body_only`).
// Property: for all `count: u8`, `<App as Holders>::count_of(count) == count`.
// Reaches: `count_of`'s signature names no module type, so the module compiles only if a body that
//   builds a `Holder` and calls `take` needs no bound; removing `take`'s bound fails the build.
#[test]
fn a_private_self_type_needs_sized_only_on_its_signatures() {
    assert_eq!(<App as Holders>::count_of(7), 7);
}
