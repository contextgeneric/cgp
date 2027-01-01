//! An `#[implicit(in foo)]` argument reads its field from the argument `foo`, not from the context.
//!
//! The functions return borrows of the values that they read, so each one also shows how its
//! result names the value it borrows from: an implicit source borrows from `self`, and a regular
//! source needs a named lifetime, or a function without `self`. A result that borrows through a
//! chain also needs a bound on the type of each link that the signature does not mention.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.
#![allow(clippy::disallowed_names)]

use cgp::core::field::impls::CloneField;
use cgp::prelude::*;

pub trait HasFooType {
    type Foo;
}

pub trait HasBarType {
    type Bar;
    type Baz;
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar)]
pub fn bar_from_implicit_foo(&self, #[implicit] foo: &Foo, #[implicit(in foo)] bar: &Bar) -> &Bar {
    bar
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar)]
pub fn cloned_bar_from_implicit_foo(
    &self,
    #[implicit] foo: &Foo,
    #[implicit(CloneField in foo)] bar: Bar,
) -> Bar {
    bar
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar)]
pub fn cloned_bar_from_cloned_foo(
    &self,
    #[implicit(CloneField)] foo: Foo,
    #[implicit(CloneField in foo)] bar: Bar,
) -> Bar {
    bar
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar)]
pub fn bar_from_foo<'a>(&self, foo: &'a Foo, #[implicit(in foo)] bar: &Bar) -> &'a Bar {
    bar
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar)]
pub fn bar_from_foo_alone(foo: &Foo, #[implicit(in foo)] bar: &Bar) -> &Bar {
    bar
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar, HasBarType.Baz)]
pub fn baz_from_foo<'a>(
    &self,
    foo: &'a Foo,
    #[implicit(in foo)] bar: &Bar,
    #[implicit(in bar)] baz: &Baz,
) -> &'a Baz
where
    Bar: 'a,
{
    baz
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar, HasBarType.Baz)]
pub fn baz_from_foo_alone<'a>(
    foo: &'a Foo,
    #[implicit(in foo)] bar: &Bar,
    #[implicit(in bar)] baz: &Baz,
) -> &'a Baz
where
    Bar: 'a,
{
    baz
}

#[cgp_fn]
#[use_type(HasFooType.Foo, HasBarType.Bar, HasBarType.Baz)]
pub fn baz_is(
    foo: &Foo,
    #[implicit(in foo)] bar: &Bar,
    #[implicit(in bar)] baz: &Baz,
    expected: &Baz,
) -> bool
where
    Baz: PartialEq,
{
    baz == expected
}

#[derive(Clone, Debug, PartialEq, HasField)]
pub struct Bar {
    pub baz: u32,
}

#[derive(Clone, HasField)]
pub struct Foo {
    pub bar: Bar,
    pub baz: u32,
}

#[derive(HasField)]
pub struct App {
    pub foo: Foo,
    pub bar: Bar,
    pub baz: u32,
}

impl HasFooType for App {
    type Foo = Foo;
}

impl HasBarType for App {
    type Bar = Bar;
    type Baz = u32;
}

fn app() -> App {
    App {
        foo: Foo {
            bar: Bar { baz: 1 },
            baz: 2,
        },
        bar: Bar { baz: 3 },
        baz: 4,
    }
}

fn other_foo() -> Foo {
    Foo {
        bar: Bar { baz: 5 },
        baz: 6,
    }
}

// Property: for all contexts, an argument `#[implicit(in foo)] bar` binds the field `bar` of the
//   context's `foo`, borrowed or through a getter, when `foo` is an implicit argument.
// Reaches: the context has a `bar` of its own, with another value.
#[test]
fn an_implicit_source_gives_its_own_field() {
    let app = app();

    assert_eq!(app.bar_from_implicit_foo(), &Bar { baz: 1 });
    assert_eq!(app.cloned_bar_from_implicit_foo(), Bar { baz: 1 });
    assert_eq!(app.cloned_bar_from_cloned_foo(), Bar { baz: 1 });
}

// Concern: the result borrows from a regular source, and Rust ties an elided lifetime to `&self`.
// Handled: the read borrows for the source's own lifetime, so a named lifetime or a function
//   without `self` gives the borrow back.
// Property: for all contexts and `foo`, `#[implicit(in foo)] bar` binds the field `bar` of `foo`.
// Reaches: the context has a `foo` and a `bar` with other values.
#[test]
fn a_regular_source_gives_its_own_field_for_its_own_lifetime() {
    let foo = other_foo();

    let bar = {
        let app = app();
        app.bar_from_foo(&foo)
    };
    assert_eq!(bar, &Bar { baz: 5 });
    assert_eq!(App::bar_from_foo_alone(&foo), &Bar { baz: 5 });
}

// Property: for all contexts and `foo`, each argument of a chain reads from the one before it.
// Relies on: the postconditions of find_source and owner_of.
// Reaches: the context, `foo`, and `bar` each have a `baz`, so only the value tells the source.
//
// Concern: the result borrows through `bar`, whose type is in no other place of the signature, so
//   nothing tells Rust that the type outlives the borrow (`E0309`).
// Handled: the functions that return the borrow state `Bar: 'a`; one that uses it does not need to.
#[test]
fn a_chain_reads_each_link_from_the_one_before_it() {
    let foo = other_foo();

    assert_eq!(app().baz_from_foo(&foo), &5);
    assert_eq!(App::baz_from_foo_alone(&foo), &5);
    assert!(App::baz_is(&foo, &5));
}
