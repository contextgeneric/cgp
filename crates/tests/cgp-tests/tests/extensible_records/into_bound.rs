//! `#[derive(HasFields)]` on structs whose type parameter has an `Into` bound of the author's.
//!
//! The conversions write each `Field` themselves, so the bound does not take part in them. This
//! holds for a bound that is inline, in the `where` clause, or on a borrow of the parameter.
//!
//! See cgp-knowledge-base/cgp/reference/traits/has_fields.md.

use core::fmt::Debug;

use cgp::core::field::traits::{FromFields, ToFields, ToFieldsRef};
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

/// A newtype, with the bound inline.
#[derive(Clone, Debug, PartialEq, HasFields)]
pub struct Name<T: Into<String>>(pub T);

/// Named fields, with the bound in the `where` clause.
#[derive(Clone, Debug, PartialEq, HasFields)]
pub struct Person<T>
where
    T: Into<String>,
{
    pub name: T,
    pub age: u8,
}

/// A bound on a borrow of the field, as the borrowed conversion makes one.
#[derive(Clone, Debug, PartialEq, HasFields)]
pub struct Label<T>
where
    for<'a> &'a T: Into<String>,
{
    pub text: T,
}

// Property: for all values `v` of a type with `#[derive(HasFields)]`,
//   `from_fields(v.to_fields()) == v`, whatever bounds the type has.
fn check_round_trip<T>(value: T)
where
    T: Clone + Debug + PartialEq + FromFields + ToFields,
{
    assert_eq!(T::from_fields(value.clone().to_fields()), value);
}

#[test]
fn round_trip_holds_for_a_newtype_with_an_inline_bound() {
    check_round_trip(Name("Alice"));
}

#[test]
fn round_trip_holds_for_named_fields_with_a_bound_in_where() {
    check_round_trip(Person {
        name: "Alice",
        age: 32,
    });
}

// Property: for all values `v` of a type with `#[derive(HasFields)]`, `v.to_fields_ref()` holds a
//   reference to each field, whatever bounds the type has.
#[test]
fn borrowed_shape_holds_references_beside_a_bound_on_a_borrow() {
    let label = Label {
        text: "draft".to_owned(),
    };

    let Cons(text, Nil) = label.to_fields_ref();
    assert!(core::ptr::eq(text.value, &label.text));

    check_round_trip(label);
}
