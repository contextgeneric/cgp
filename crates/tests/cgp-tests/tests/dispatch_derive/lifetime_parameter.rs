//! Dispatch on a trait with lifetime parameters, which the walk must declare before its type
//! parameters, with the bounds that they have.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Prefixer)]
#[derive_dispatch]
pub trait CanPrefix<'a, T> {
    fn prefix(&self, #[dispatch] value: &T, text: &'a str) -> String;
}

#[cgp_component(Joiner)]
#[derive_dispatch]
pub trait CanJoin<'a, 'b: 'a, T> {
    fn join(&self, #[dispatch] value: &T, text: &'a &'b str) -> &'a str;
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

#[cgp_impl(new JoinHash)]
impl<'a, 'b: 'a> Joiner<'a, 'b, Hash> {
    fn join(&self, _value: &Hash, text: &'a &'b str) -> &'a str {
        text
    }
}

#[cgp_impl(new JoinStar)]
impl<'a, 'b: 'a> Joiner<'a, 'b, Star> {
    fn join(&self, _value: &Star, _text: &'a &'b str) -> &'a str {
        "*"
    }
}

pub struct App;

delegate_components! {
    App {
        open { PrefixerComponent, JoinerComponent };

        @PrefixerComponent.Hash: PrefixHash,
        @PrefixerComponent.Star: PrefixStar,
        @PrefixerComponent.Mark: UseDispatch,

        @JoinerComponent.Hash: JoinHash,
        @JoinerComponent.Star: JoinStar,
        @JoinerComponent.Mark: UseDispatch,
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

// Property: for all variants `V(p)` and text `t`, `App.join(&Mark::V(p), t)` equals
//   `App.join(&p, t)`, also where a lifetime of the trait has a bound.
// Relies on: `#[derive(CgpData)]`'s extractors, as above.
// Reaches: `&'a &'b str` in the walk's method is well formed only with `'b: 'a`, so a walk
//   without the bound fails to compile.
#[test]
fn dispatch_on_a_trait_with_a_bound_on_a_lifetime_parameter() {
    assert_eq!(App.join(&Mark::Hash(Hash), &"x"), "x");
    assert_eq!(App.join(&Mark::Star(Star), &"x"), "*");
}
