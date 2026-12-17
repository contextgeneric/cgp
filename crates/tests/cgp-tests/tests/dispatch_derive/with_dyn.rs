//! A component that takes both `#[derive_dyn]` and `#[derive_dispatch]`: `UseDyn` and
//! `UseDispatch` each implement the provider trait, and a dyn value stored in a field can be a
//! `UseDispatch`.

use core::fmt::Debug;
use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDispatch, UseDyn};
use cgp::prelude::*;

#[cgp_component(Labeler)]
#[derive_dyn]
#[derive_dispatch]
pub trait CanLabel<T> {
    fn label(&self, #[dispatch] value: &T) -> String;
}

#[derive(Debug, CgpData)]
pub enum Fruit {
    Apple(Apple),
    Pear(Pear),
}

#[derive(Debug)]
pub struct Apple;
#[derive(Debug)]
pub struct Pear;

#[cgp_impl(new LabelDebug)]
impl<T: Debug> Labeler<T> {
    fn label(&self, value: &T) -> String {
        format!("{value:?}")
    }
}

#[cgp_impl(new LabelApple)]
impl Labeler<Apple> {
    fn label(&self, _value: &Apple) -> String {
        "apple".to_owned()
    }
}

#[derive(HasField)]
pub struct App {
    pub labeler: Arc<dyn DynLabeler<App, Fruit>>,
}

delegate_components! {
    App {
        open LabelerComponent;

        @LabelerComponent.Apple: LabelApple,
        @LabelerComponent.Fruit: UseDyn<Symbol!("labeler")>,
    }
}

check_components! {
    App {
        LabelerComponent: [Apple, Fruit],
    }
}

// Property: for all variants `V(p)` of `Fruit`, an `App` whose field holds
//   `AsDyn<UseDispatch<LabelDebug>>` labels `Fruit::V(p)` as `LabelDebug` labels `p`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Fruit` is wired to `UseDyn`, so the call goes through the stored dyn value, whose
//   provider is `UseDispatch<LabelDebug>`; `Apple`'s own entry still serves a direct call.
#[test]
fn dispatch_inside_a_dyn_value() {
    let app = App {
        labeler: Arc::new(AsDyn::<UseDispatch<LabelDebug>>::new()),
    };

    assert_eq!(app.label(&Fruit::Pear(Pear)), "Pear");
    assert_eq!(app.label(&Fruit::Apple(Apple)), "Apple");
    assert_eq!(app.label(&Apple), "apple");
}
