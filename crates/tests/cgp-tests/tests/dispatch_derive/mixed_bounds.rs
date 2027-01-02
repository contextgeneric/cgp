//! `#[derive_dispatch]` on a component with two supertraits, one of which names the dispatched
//! type.
//!
//! A component's supertraits reach its provider trait as one predicate, as
//! `Context: HasErrorType + CanMeasure<V>`. The walk has no `V`, so it states the bounds that do
//! not name it, which its signatures need: here `Result<usize, Context::Error>` needs
//! `HasErrorType`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

pub struct Book(pub usize);

pub struct Pen;

#[derive(CgpVariant)]
pub enum Item {
    Book(Book),
    Pen(Pen),
}

pub trait CanMeasure<V> {
    fn measure(&self, value: &V) -> usize;
}

#[cgp_component(Checker)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanCheck<V>: CanMeasure<V> {
    fn check(&self, #[dispatch] value: &V) -> Result<usize, Error>;
}

#[cgp_impl(new CheckMeasure)]
#[use_type(HasErrorType.Error)]
impl<V> Checker<V>
where
    Self: CanMeasure<V>,
{
    fn check(&self, value: &V) -> Result<usize, Error> {
        Ok(self.measure(value))
    }
}

#[cgp_impl(new RefuseAll)]
#[use_type(HasErrorType.{Error = String})]
impl<V> Checker<V>
where
    Self: CanMeasure<V>,
{
    fn check(&self, _value: &V) -> Result<usize, Error> {
        Err("refused".to_owned())
    }
}

pub struct App;

impl CanMeasure<Book> for App {
    fn measure(&self, value: &Book) -> usize {
        value.0
    }
}

impl CanMeasure<Pen> for App {
    fn measure(&self, _value: &Pen) -> usize {
        1
    }
}

impl CanMeasure<Item> for App {
    fn measure(&self, _value: &Item) -> usize {
        0
    }
}

delegate_components! {
    App {
        open CheckerComponent;

        ErrorTypeProviderComponent: UseType<String>,

        @CheckerComponent.Book: CheckMeasure,
        @CheckerComponent.Pen: RefuseAll,
        @CheckerComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        CheckerComponent: [Book, Pen, Item],
    }
}

// Concern: one predicate holds both supertraits, and the one that names `V` could take
//   `HasErrorType` with it, so that the walk could not name the error.
// Handled: the walk keeps each bound of a predicate that does not name `V`.
// Property: for all variants `V(p)`, `App.check(&Item::V(p))` returns what `App.check(&p)` does.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Inputs: a variant whose provider succeeds, and one whose provider returns the context's error;
//   `App` measures an `Item` itself as 0, so an answer for the enum would differ.
#[test]
fn a_supertrait_that_names_the_dispatched_type_leaves_the_other_to_the_walk() {
    assert_eq!(App.check(&Item::Book(Book(3))), Ok(3));
    assert_eq!(App.check(&Item::Pen(Pen)), Err("refused".to_owned()));
}
