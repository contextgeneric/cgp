//! A provider whose context parameter has a name of its own, such as `_App`.
//!
//! `self` becomes the argument `__context__`, whatever the context is called, so no name of the
//! body or of an argument can take its place.
//!
//! See cgp-knowledge-base/cgp/implementation/framework.md#reserved-names.

use cgp::prelude::*;

#[cgp_component(Scorer)]
pub trait CanScore {
    fn score(&self, _app: u32) -> u32;
}

pub trait HasBonus {
    fn bonus(&self) -> u32;
}

pub struct App;

impl HasBonus for App {
    fn bonus(&self) -> u32 {
        1
    }
}

// A `u8` has a bonus too, so a `self` that read the variable would compile.
impl HasBonus for u8 {
    fn bonus(&self) -> u32 {
        u32::from(*self)
    }
}

// The argument is named after the context.
#[cgp_impl(new ScoreWithArgument)]
impl<_App: HasBonus> Scorer for _App {
    fn score(&self, _app: u32) -> u32 {
        self.bonus() + _app
    }
}

// Concern: a variable of the body that is named after the context could stand in for `self`, and
// give the bonus of the variable.
#[cgp_impl(new ScoreWithVariable)]
impl<_App: HasBonus> Scorer for _App {
    fn score(&self, extra: u32) -> u32 {
        let _app = 7u8;

        self.bonus() + extra
    }
}

// Property: for all names of a context, `self` in a provider's body is the context.
#[test]
fn self_is_the_context_whatever_its_name() {
    assert_eq!(ScoreWithArgument::score(&App, 10), 11);
    assert_eq!(ScoreWithVariable::score(&App, 10), 11);
}
