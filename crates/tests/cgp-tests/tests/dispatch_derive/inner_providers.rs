//! The inner provider that `UseDispatch` calls on each payload: the default `UseContext`, a named
//! provider that serves every variant, and a nested enum whose payload dispatches again.

use core::fmt::Debug;

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Labeler)]
#[derive_dispatch]
pub trait CanLabel<T> {
    fn label(&self, #[dispatch] value: &T) -> String;
}

#[derive(Debug, CgpData)]
pub enum Animal {
    Cat(Cat),
    Dog(Dog),
}

#[derive(Debug, CgpData)]
pub enum Thing {
    Animal(Animal),
    Rock(Rock),
}

#[derive(Debug)]
pub struct Cat;
#[derive(Debug)]
pub struct Dog;
#[derive(Debug)]
pub struct Rock;

#[cgp_impl(new LabelCat)]
impl Labeler<Cat> {
    fn label(&self, _value: &Cat) -> String {
        "meow".to_owned()
    }
}

#[cgp_impl(new LabelDog)]
impl Labeler<Dog> {
    fn label(&self, _value: &Dog) -> String {
        "woof".to_owned()
    }
}

#[cgp_impl(new LabelRock)]
impl Labeler<Rock> {
    fn label(&self, _value: &Rock) -> String {
        "...".to_owned()
    }
}

#[cgp_impl(new LabelDebug)]
impl<T: Debug> Labeler<T> {
    fn label(&self, value: &T) -> String {
        format!("{value:?}")
    }
}

pub struct App;

delegate_components! {
    App {
        open LabelerComponent;

        @LabelerComponent.Cat: LabelCat,
        @LabelerComponent.Dog: LabelDog,
        @LabelerComponent.Rock: LabelRock,
        @LabelerComponent.{Animal, Thing}: UseDispatch,
    }
}

pub struct Debugging;

delegate_components! {
    Debugging {
        open LabelerComponent;

        @LabelerComponent.Animal: UseDispatch<LabelDebug>,
    }
}

check_components! {
    App {
        LabelerComponent: [Animal, Thing],
    }
}

check_components! {
    Debugging {
        LabelerComponent: Animal,
    }
}

// Property: for all variants `V(p)` of the nested `Thing`, `App.label(&Thing::V(p))` equals
//   `App.label(&p)`; a payload that is itself an enum dispatches again through its own entry.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Thing::Animal`'s payload is `Animal`, which `App` wires to `UseDispatch` as well, so
//   the inner `UseContext` call dispatches a second time; `Thing::Rock` stops at one step.
#[test]
fn dispatch_through_a_nested_enum() {
    assert_eq!(App.label(&Thing::Animal(Animal::Dog(Dog))), "woof");
    assert_eq!(App.label(&Thing::Animal(Animal::Cat(Cat))), App.label(&Cat));
    assert_eq!(App.label(&Thing::Rock(Rock)), "...");
}

// Property: for all variants `V(p)`, `Debugging.label(&Animal::V(p))` equals
//   `LabelDebug::label(&Debugging, &p)`: a named inner provider serves every variant, and no
//   per-variant entry is wired.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Debugging` wires only `Animal`, so a call through `UseContext` would not compile.
#[test]
fn dispatch_to_a_named_inner_provider() {
    assert_eq!(Debugging.label(&Animal::Cat(Cat)), "Cat");
    assert_eq!(
        Debugging.label(&Animal::Dog(Dog)),
        <LabelDebug as Labeler<Debugging, Dog>>::label(&Debugging, &Dog),
    );
}
