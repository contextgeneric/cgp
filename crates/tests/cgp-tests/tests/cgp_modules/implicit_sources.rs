//! Module functions whose `#[implicit(in ...)]` arguments read from another argument: a module
//! type, a type or a lifetime over the module's `#[generics]`, and two types that have a field of
//! one name.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasQuantityType {
    type Quantity;
}

#[cgp_module]
#[use_type(HasQuantityType.Quantity)]
pub mod transfers {
    use cgp::prelude::*;

    use super::HasQuantityType;

    #[derive(HasField)]
    pub struct Amount {
        pub quantity: Quantity,
    }

    #[derive(HasField)]
    struct Limit {
        pub quantity: Quantity,
    }

    pub fn new_amount(quantity: Quantity) -> Amount {
        Amount { quantity }
    }

    pub fn is_amount(
        &self,
        amount: &Amount,
        #[implicit(in amount)] quantity: &Quantity,
        expected: &Quantity,
    ) -> bool
    where
        Quantity: PartialEq,
    {
        quantity == expected
    }

    pub fn is_limit(&self, #[implicit] quantity: &Quantity, limit: Quantity) -> bool
    where
        Quantity: PartialEq,
    {
        let limit = Limit { quantity: limit };
        self.has_limit(&limit, quantity)
    }

    fn has_limit(
        &self,
        limit: &Limit,
        expected: &Quantity,
        #[implicit(in limit)] quantity: &Quantity,
    ) -> bool
    where
        Quantity: PartialEq,
    {
        quantity == expected
    }
}

#[cgp_module]
#[generics('a, Body)]
pub mod requests {
    use super::{Request, Response};

    pub fn title_of(
        request: &Request<'a, Body>,
        #[implicit(in request)] title: &&'a str,
    ) -> &'a str {
        title
    }

    pub fn body_id(body: &Body, #[implicit(in body)] id: u32) -> u32 {
        id
    }

    pub fn response_id(response: &Response, #[implicit(in response)] id: u64) -> u64 {
        id
    }
}

#[derive(HasField)]
pub struct Request<'a, Body> {
    pub title: &'a str,
    pub body: Body,
}

#[derive(HasField)]
pub struct Body {
    pub id: u32,
}

#[derive(HasField)]
pub struct Response {
    pub id: u64,
}

#[derive(HasField)]
pub struct App {
    pub quantity: u32,
}

impl HasQuantityType for App {
    type Quantity = u32;
}

// Concern: a bound on the module type `Self::Amount` in the impl that defines it overflows
//   (`E0275`).
// Handled: the rewrite of the impls' predicates turns the owner of the bound into the type's alias.
// Property: a public and a private module type give their own field.
// Reaches: the context has a `quantity` of its own.
#[test]
fn a_module_type_is_a_source() {
    let app = App { quantity: 1 };
    let amount = App::new_amount(2);

    assert!(app.is_amount(&amount, &2));
    assert!(!app.is_amount(&amount, &1));

    assert!(app.is_limit(1));
    assert!(!app.is_limit(2));
}

// Property: a source can name the module's own type and lifetime parameters, and two functions can
//   read a field of one name from two types, with two field types.
#[test]
fn a_source_names_the_module_generics() {
    let request = Request {
        title: "hello",
        body: Body { id: 1 },
    };

    assert_eq!(App::title_of(&request), "hello");
    assert_eq!(<App as Requests<'_, Body>>::body_id(&request.body), 1);
    assert_eq!(
        <App as Requests<'_, Body>>::response_id(&Response { id: 2 }),
        2
    );
}
