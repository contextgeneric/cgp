//! Dispatch on a trait with a lifetime parameter, which the walk must declare before its type
//! parameters.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Prefixer)]
#[derive_dispatch]
pub trait CanPrefix<'a, T> {
    fn prefix(&self, #[dispatch] value: &T, text: &'a str) -> String;
}

#[derive(Debug, CgpData)]
pub enum Mark {
    Hash(Hash),
    Star(Star),
}

#[derive(Debug)]
pub struct Hash;
#[derive(Debug)]
pub struct Star;

#[cgp_impl(new PrefixHash)]
impl<'a> Prefixer<'a, Hash> {
    fn prefix(&self, _value: &Hash, text: &'a str) -> String {
        format!("#{text}")
    }
}

#[cgp_impl(new PrefixStar)]
impl<'a> Prefixer<'a, Star> {
    fn prefix(&self, _value: &Star, text: &'a str) -> String {
        format!("*{text}")
    }
}

pub struct App;

delegate_components! {
    App {
        open PrefixerComponent;

        @PrefixerComponent.Hash: PrefixHash,
        @PrefixerComponent.Star: PrefixStar,
        @PrefixerComponent.Mark: UseDispatch,
    }
}

// Concern: the provider trait adds its context parameter to the trait's own, so a walk that
//   copied the parameters in the wrong order would declare `'a` after a type parameter and fail
//   to compile.
// Handled: the walk takes the provider trait's parameters in their declared order, `'a` first,
//   after its own `'__a__`.
// Property: for all variants `V(p)` and text `t`, `App.prefix(&Mark::V(p), t)` equals
//   `App.prefix(&p, t)`, for a trait with a lifetime parameter.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn dispatch_on_a_trait_with_a_lifetime_parameter() {
    let text = String::from("x");
    assert_eq!(
        App.prefix(&Mark::Hash(Hash), &text),
        App.prefix(&Hash, &text)
    );
    assert_eq!(App.prefix(&Mark::Star(Star), &text), "*x");
}
