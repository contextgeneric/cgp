//! Dispatch methods whose signatures elide lifetimes, at any depth: a borrow returned from `&self`
//! beside a borrowed argument, a reference nested in `Option`, a borrow returned from an argument
//! of a by-value `self`, and a `Fn(&str)` bound that binds its own lifetime.
//!
//! The component form differs here: `#[cgp_component]` rejects
//! `fn label(&self, suffix: &str) -> &str` with `E0106`, since its provider trait takes the context
//! as an argument, so the elided return lifetime has two borrowed inputs to come from. The two
//! methods that return a borrow of the receiver beside another borrowed argument therefore name the
//! receiver's lifetime, and the returned borrow keeps it.
//!
//! Ported from `auto_dispatch/elided_lifetimes.rs`; see
//! cgp-knowledge-base/cgp/reference/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

pub struct Circle {
    pub name: String,
}

pub struct Square {
    pub name: String,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_component(Labeler)]
#[derive_dispatch]
pub trait CanLabel {
    fn label<'a>(#[dispatch] &'a self, suffix: &str) -> &'a str;
}

#[cgp_component(Finder)]
#[derive_dispatch]
pub trait CanFind {
    fn find<'a>(#[dispatch] &'a self, key: Option<&str>) -> Option<&'a str>;
}

#[cgp_component(Picker)]
#[derive_dispatch]
pub trait CanPick {
    fn pick(#[dispatch] self, fallback: &str) -> &str;
}

#[cgp_component(Measurer)]
#[derive_dispatch]
pub trait CanMeasure {
    fn measure(#[dispatch] &self, measure: &dyn Fn(&str) -> usize) -> usize;
}

impl CanLabel for Circle {
    fn label<'a>(&'a self, _suffix: &str) -> &'a str {
        &self.name
    }
}

impl CanLabel for Square {
    fn label<'a>(&'a self, _suffix: &str) -> &'a str {
        &self.name
    }
}

impl CanFind for Circle {
    fn find<'a>(&'a self, key: Option<&str>) -> Option<&'a str> {
        key.map(|_| self.name.as_str())
    }
}

impl CanFind for Square {
    fn find<'a>(&'a self, _key: Option<&str>) -> Option<&'a str> {
        None
    }
}

impl CanPick for Circle {
    fn pick(self, fallback: &str) -> &str {
        fallback
    }
}

impl CanPick for Square {
    fn pick(self, fallback: &str) -> &str {
        fallback
    }
}

impl CanMeasure for Circle {
    fn measure(&self, measure: &dyn Fn(&str) -> usize) -> usize {
        measure(&self.name)
    }
}

impl CanMeasure for Square {
    fn measure(&self, measure: &dyn Fn(&str) -> usize) -> usize {
        measure(&self.name)
    }
}

delegate_components! {
    Shape {
        [LabelerComponent, FinderComponent, PickerComponent, MeasurerComponent]: UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Shape` and each method `m`, `Shape::V(p).m(..)` equals
//   `p.m(..)`, with each elided lifetime read as the trait's own signature reads it.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the label's borrow comes from the enum and outlives `suffix`, which a walk that tied it
//   to `suffix` would reject; `pick` returns its argument's borrow from a consumed enum.
#[test]
fn dispatch_methods_with_elided_lifetimes() {
    let shape = Shape::Circle(Circle {
        name: "circle".to_owned(),
    });

    let label = {
        let suffix = String::from("!");
        shape.label(&suffix)
    };
    assert_eq!(label, "circle");

    assert_eq!(shape.find(Some("key")), Some("circle"));
    assert_eq!(shape.measure(&|name| name.len()), 6);
    assert_eq!(
        Shape::Square(Square {
            name: "square".to_owned()
        })
        .pick("fallback"),
        "fallback"
    );
}
