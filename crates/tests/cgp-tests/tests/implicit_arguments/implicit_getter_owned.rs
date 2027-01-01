//! The `#[implicit(G)]` getter argument on an owned value, through `#[cgp_fn]` and
//! `#[cgp_impl]`: `CloneField` clones the field and leaves the stored value intact.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::CloneField;
use cgp::prelude::*;

#[cgp_fn]
pub fn greeting(&self, #[implicit(CloneField)] name: String) -> String {
    format!("Hello, {name}!")
}

#[cgp_fn]
pub fn shout(&self, #[implicit(CloneField)] name: String) -> String {
    let mut name = name;
    name.push('!');
    name
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetClone)]
impl Greeter {
    fn greet(&self, #[implicit(CloneField)] name: String) -> String {
        format!("Hi, {name}!")
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_and_check_components! {
    Person {
        GreeterComponent: GreetClone,
    }
}

// Property: for all contexts with a field `x: T` where `T: Clone`,
// `#[implicit(CloneField)] x: T` binds a clone, and the field keeps its value
// after the body changes the clone.
// Relies on: `CloneField`'s `ValueGetter` impl over `UseContext`'s `FieldGetter`
// impl.
// Reaches: the context's field is named `name` and holds a `String`.
#[test]
fn clone_field_reads_a_clone_and_leaves_the_field_intact() {
    let person = Person {
        name: "Ada".to_owned(),
    };

    assert_eq!(person.greeting(), "Hello, Ada!");
    assert_eq!(person.greet(), "Hi, Ada!");
    assert_eq!(person.shout(), "Ada!");
    assert_eq!(person.name, "Ada");
}
