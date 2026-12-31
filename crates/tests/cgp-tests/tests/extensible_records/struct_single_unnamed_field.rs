//! `#[derive(HasFields)]` on a struct with one unnamed field.
//!
//! Its shape is a list with one entry, tagged `Index<0>`, as the shape of every
//! other struct is a list. The derive expansion is owned by this concept.
//!
//! See cgp-knowledge-base/cgp/reference/traits/has_fields.md.

use cgp::core::field::traits::{FromFields, ToFields, ToFieldsRef};
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_derive_has_fields;

// Shows: both shapes are a list with one entry tagged `Index<0>`, and each conversion takes the
//   field out of that entry or puts it there.
snapshot_derive_has_fields! {
    #[derive(HasFields)]
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Person(String);

    expand_person(output) {
        insta::assert_snapshot!(output, @"
        impl HasFields for Person {
            type Fields = Cons<Field<Index<0>, String>, Nil>;
        }
        impl HasFieldsRef for Person {
            type FieldsRef<'__a> = Cons<Field<Index<0>, &'__a String>, Nil> where Self: '__a;
        }
        impl FromFields for Person {
            fn from_fields(Cons(__field_0__, Nil): Self::Fields) -> Self {
                Self(__field_0__.value)
            }
        }
        impl ToFields for Person {
            fn to_fields(self) -> Self::Fields {
                Cons(
                    Field {
                        value: self.0,
                        phantom: ::core::marker::PhantomData,
                    },
                    Nil,
                )
            }
        }
        impl ToFieldsRef for Person {
            fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
            where
                Self: '__a,
            {
                Cons(
                    Field {
                        value: &self.0,
                        phantom: ::core::marker::PhantomData,
                    },
                    Nil,
                )
            }
        }
        ")
    }
}

// Property: the shape of a struct with one unnamed field holds the field's value, owned and
// borrowed, and gives the struct back.
#[test]
fn one_unnamed_field_is_a_list_with_one_entry() {
    let name = "Alice".to_owned();
    let person = Person(name.clone());

    let Cons(entry, Nil) = person.to_fields_ref();
    assert_eq!(entry.value, &name);

    let fields = person.clone().to_fields();
    let Cons(entry, Nil) = &fields;
    assert_eq!(entry.value, name);

    assert_eq!(Person::from_fields(fields), person);
}

#[derive(HasFields)]
pub struct HoldsNil(pub Nil);

#[derive(HasFields)]
pub struct Unit;

// Concern: a field whose own type is a list could pass for the list of its struct's fields.
// Handled: the field is the value of an entry, so the struct has another shape than a unit struct.
#[test]
fn a_field_that_is_a_list_stays_one_field() {
    let Cons(entry, Nil) = HoldsNil(Nil).to_fields();
    let Nil = entry.value;

    let Nil = Unit.to_fields();
}
