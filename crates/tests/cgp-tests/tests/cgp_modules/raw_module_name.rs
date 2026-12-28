//! `#[cgp_module]` on a module and a type named with raw identifiers.
//!
//! The trait, the hidden trait of the private functions, and the inner module of the types take
//! their names without the `r#` prefix, which cannot stand inside a longer identifier. So the
//! module `r#move` gives the trait `Move`. A type keeps its name, with the prefix.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.
#![allow(non_camel_case_types)]

use cgp::prelude::*;

#[cgp_type]
pub trait HasStepsType {
    type Steps;
}

#[cgp_module]
#[use_type(HasStepsType.{Steps = u32})]
pub mod r#move {
    use super::HasStepsType;

    pub struct r#type {
        pub steps: Steps,
    }

    pub fn new_move(&self) -> r#type {
        r#type {
            steps: self.default_steps(),
        }
    }

    pub fn distance(&self, r#move: &r#type) -> u32 {
        r#move.steps * 2
    }

    fn default_steps(&self) -> u32 {
        3
    }
}

pub struct App;

delegate_components! {
    App {
        StepsTypeProviderComponent: UseType<u32>,
    }
}

fn distance_of<Context: Move>(context: &Context) -> u32 {
    context.distance(&context.new_move())
}

#[test]
fn a_raw_module_name_gives_a_plain_trait_name() {
    assert_eq!(distance_of(&App), 6);
}
