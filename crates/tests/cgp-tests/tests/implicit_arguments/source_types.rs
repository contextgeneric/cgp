//! The types that an `#[implicit(in ...)]` source can have beside an imported abstract type: a type
//! parameter, a parameter of the impl alone, and `Self`, with an import that resolves on the
//! source's own type.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasUserType {
    type User;
}

#[cgp_type]
pub trait HasUserIdType {
    type UserId;
}

#[cgp_fn]
#[use_type(HasUserIdType.UserId)]
pub fn is_recipient<Request>(
    user: &UserId,
    request: &Request,
    #[implicit(in request)] recipient: &UserId,
) -> bool
where
    UserId: PartialEq,
{
    user == recipient
}

#[cgp_fn]
#[impl_generics(Config)]
pub fn database_url(
    &self,
    #[implicit] config: &Config,
    #[implicit(in config)] name: &str,
) -> String {
    format!("db://{name}")
}

#[cgp_fn]
pub fn has_same_name(
    &self,
    other: &Self,
    #[implicit(in other)] name: &str,
    expected: &str,
) -> bool {
    name == expected
}

#[cgp_fn]
#[use_type(HasUserType.User, HasUserIdType.UserId in User)]
pub fn is_user(
    &self,
    #[implicit] user: &User,
    #[implicit(in user)] user_id: &UserId,
    expected: &UserId,
) -> bool
where
    UserId: PartialEq,
{
    user_id == expected
}

#[derive(HasField)]
pub struct Transfer {
    pub recipient: u32,
}

#[derive(HasField)]
pub struct DatabaseConfig {
    pub name: String,
}

#[derive(HasField)]
pub struct Person {
    pub user_id: u64,
}

impl HasUserIdType for Person {
    type UserId = u64;
}

#[derive(HasField)]
pub struct App {
    pub config: DatabaseConfig,
    pub name: String,
    pub recipient: u32,
    pub user: Person,
    pub user_id: u64,
}

impl HasUserType for App {
    type User = Person;
}

impl HasUserIdType for App {
    type UserId = u32;
}

fn app(name: &str) -> App {
    App {
        config: DatabaseConfig {
            name: format!("{name}-config"),
        },
        name: name.to_owned(),
        recipient: 1,
        user: Person { user_id: 2 },
        user_id: 3,
    }
}

// Property: for all requests with a `recipient`, a function without `self` reads it from its
//   argument, whose type is a parameter of the trait.
#[test]
fn a_type_parameter_is_a_source_without_self() {
    let transfer = Transfer { recipient: 7 };

    assert!(App::is_recipient(&7, &transfer));
    assert!(!App::is_recipient(&1, &transfer));
}

// Property: for all contexts whose `config` has a `name`, the function reads it, and its trait does
//   not name the type of `config`.
// Reaches: the context has a `name` of its own.
#[test]
fn a_parameter_of_the_impl_alone_is_a_source() {
    fn url(context: &impl DatabaseUrl) -> String {
        context.database_url()
    }

    assert_eq!(url(&app("main")), "db://main-config");
}

// Property: for all two contexts, a `&Self` argument is a source beside `self`.
// Reaches: `self` has another name.
#[test]
fn another_value_of_the_context_is_a_source() {
    assert!(app("main").has_same_name(&app("other"), "other"));
    assert!(!app("main").has_same_name(&app("other"), "main"));
}

// Concern: `in User` resolves an import on the type `User`, and `in user` reads a field from the
//   argument `user`, in one signature.
// Handled: `#[use_type]` rewrites the types, and the extraction reads the argument.
// Reaches: the context has a `user_id` and another type `UserId`.
#[test]
fn an_import_on_the_source_type_stands_beside_a_read_from_the_source() {
    assert!(app("main").is_user(&2));
    assert!(!app("main").is_user(&3));
}
