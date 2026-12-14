//! A default method whose parameter is `mut` keeps a valid declaration in the dyn-compatible trait,
//! which drops the default body.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(Counter)]
#[derive_dyn]
pub trait CanCount {
    fn count(&self, mut start: u32) -> u32 {
        start += 1;
        start
    }
}

#[cgp_impl(new CountByTen)]
impl Counter {
    fn count(&self, start: u32) -> u32 {
        start + 10
    }
}

#[derive(HasField)]
pub struct Tally {
    pub counter: Box<dyn DynCounter<Tally>>,
}

delegate_components! {
    Tally {
        CounterComponent: UseDyn<Symbol!("counter")>,
    }
}

// Concern: a declaration without a body may not bind a `mut` parameter, so the dyn-compatible trait
//   would fail to compile if it kept the default method's `mut start`.
// Handled: `to_dyn_trait` removes `mut` from each parameter when it drops the default body.
// Property: for all providers P stored as `AsDyn<P>`, `c.count(s)` returns `P`'s count for s.
#[test]
fn a_mut_parameter_leaves_a_valid_declaration() {
    let tally = Tally {
        counter: Box::new(AsDyn::<CountByTen>::new()),
    };

    assert_eq!(tally.count(5), 15);
}
