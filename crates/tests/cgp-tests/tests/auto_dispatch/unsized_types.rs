//! `#[cgp_auto_dispatch]` on a trait whose associated type may lack a known size, such as `str`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasLabel {
    type Label: ?Sized + Display;

    fn label(&self) -> &Self::Label;
}

pub struct Named(pub String);

pub struct Unnamed;

#[derive(CgpData)]
pub enum Item {
    Named(Named),
    Unnamed(Unnamed),
}

impl HasLabel for Named {
    type Label = str;

    fn label(&self) -> &str {
        &self.0
    }
}

impl HasLabel for Unnamed {
    type Label = str;

    fn label(&self) -> &str {
        "unnamed"
    }
}

// Property: for all variants `V(p)` of `Item`, `Item::V(p).label()` equals `p.label()`, where
//   the shared associated type is `str`.
#[test]
fn shares_an_unsized_associated_type() {
    assert_eq!(Item::Named(Named("a".to_owned())).label(), "a");
    assert_eq!(Item::Unnamed(Unnamed).label(), "unnamed");
}
