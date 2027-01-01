//! A module's attributes resolve inside the module, where the code they generate lives, so an
//! attribute that names its trait through `super::` reaches the module's parent, as a path in the
//! body would.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

/// A check that every context passes.
pub trait CanCheck {
    /// Checks.
    fn check(&self) -> bool;
}

impl<Context> CanCheck for Context {
    fn check(&self) -> bool {
        true
    }
}

#[cgp_module]
#[uses(super::CanCheck)]
pub mod checks {
    /// Checks through the parent's trait.
    pub fn checked(&self) -> bool {
        self.check()
    }
}

pub struct App;

// Property: `#[uses(super::CanCheck)]` names the parent's trait from inside the module.
// Relies on: the emission without an inserted `use super::*;`.
// Reaches: the module's body does not import `CanCheck`, so only the attribute's `super::` path
//   resolves it.
#[test]
fn super_path_in_an_attribute_reaches_the_parent() {
    assert!(App.checked());
}
