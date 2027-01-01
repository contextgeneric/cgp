//! Dispatch on a marked borrow that names its lifetime: a method lifetime on an argument, which the
//! walk takes as its own `'__a__`, and a trait lifetime parameter on the receiver, which the walk
//! keeps as it is, so the enum may borrow for that lifetime.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Labeler)]
#[derive_dispatch]
pub trait CanLabel<T> {
    fn label<'a>(&self, #[dispatch] value: &'a T, other: &'a str) -> &'a str;
}

#[cgp_component(Prefixer)]
#[derive_dispatch]
pub trait CanPrefix<'a> {
    fn prefix(#[dispatch] &'a self) -> &'a str;
}

#[derive(Debug, CgpData)]
pub enum Item {
    Named(Named),
    Blank(Blank),
}

#[derive(Debug)]
pub struct Named(pub String);
#[derive(Debug)]
pub struct Blank;

#[cgp_impl(new LabelNamed)]
impl Labeler<Named> {
    fn label<'a>(&self, value: &'a Named, _other: &'a str) -> &'a str {
        &value.0
    }
}

#[cgp_impl(new LabelBlank)]
impl Labeler<Blank> {
    fn label<'a>(&self, _value: &'a Blank, other: &'a str) -> &'a str {
        other
    }
}

pub struct App;

delegate_components! {
    App {
        open LabelerComponent;

        @LabelerComponent.Named: LabelNamed,
        @LabelerComponent.Blank: LabelBlank,
        @LabelerComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        LabelerComponent: Item,
    }
}

#[derive(Debug, CgpData)]
pub enum Borrowing<'x> {
    Word(Word<'x>),
    Count(Count),
}

#[derive(Debug)]
pub struct Word<'x>(pub &'x str);
#[derive(Debug)]
pub struct Count(pub String);

impl<'a> CanPrefix<'a> for Word<'_> {
    fn prefix(&'a self) -> &'a str {
        self.0
    }
}

impl<'a> CanPrefix<'a> for Count {
    fn prefix(&'a self) -> &'a str {
        &self.0
    }
}

delegate_components! {
    <'x> Borrowing<'x> {
        PrefixerComponent: UseDispatch,
    }
}

// Property: for all variants `V(p)` of `Item` and all `o`, `App.label(&Item::V(p), o)` equals
//   `App.label(&p, o)`, and the returned borrow lives for the method's `'a`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Named` returns a borrow of the payload and `Blank` a borrow of the other argument, so
//   both inputs that `'a` names reach the result.
#[test]
fn dispatch_on_an_argument_with_a_method_lifetime() {
    let item = Item::Named(Named("named".to_owned()));
    let other = String::from("other");

    assert_eq!(
        App.label(&item, &other),
        App.label(&Named("named".to_owned()), &other)
    );
    assert_eq!(App.label(&Item::Blank(Blank), &other), "other");
}

// Concern: a receiver borrowed for the trait's lifetime parameter, `&'a self`, could take a
//   separate `'__a__` in the walk, which the inner call's `&'a` would then outlive.
// Handled: the walk keeps the trait's `'a`, and `UseDispatch`'s impl bounds the walk at `'a` with
//   `Borrowing<'x>: 'a`, without a `for<'__a__>` bound, so an enum that borrows a local value
//   dispatches by reference.
// Property: for all variants `V(p)` of `Borrowing`, `Borrowing::V(p).prefix()` equals `p.prefix()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the word borrows a local `String`, so the enum's lifetime is shorter than `'static`.
#[test]
fn dispatch_on_a_receiver_with_a_trait_lifetime() {
    let text = String::from("local");

    assert_eq!(Borrowing::Word(Word(&text)).prefix(), Word(&text).prefix());
    assert_eq!(
        Borrowing::Count(Count("count".to_owned())).prefix(),
        "count"
    );
}
