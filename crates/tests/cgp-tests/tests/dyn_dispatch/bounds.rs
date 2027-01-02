//! The bounds of a component, divided between the dyn-compatible trait and the impls.
//!
//! The dyn-compatible trait has no parameter for the value, so a bound on the value becomes its
//! supertrait, and a bound that names the value elsewhere stays on the impls. Every other bound
//! stays on the trait, whose signatures may need it.

use core::fmt::Debug;

use cgp::core::component::UseDynDispatch;
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

pub trait CanMeasure<Value> {
    fn measure(&self, value: &Value) -> usize;
}

#[cgp_component(Checker)]
#[derive_dyn_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanCheck<Value: Debug, Pattern: Debug + PartialEq<Value>>: CanMeasure<Value> {
    fn check(&self, #[dispatch] value: &Value, pattern: &Pattern) -> Result<usize, Error>;
}

#[cgp_impl(new CheckLength)]
#[use_type(HasErrorType.{Error = String})]
impl<Value, Pattern> Checker<Value, Pattern>
where
    Value: Debug,
    Pattern: Debug + PartialEq<Value>,
    Self: CanMeasure<Value>,
{
    fn check(&self, value: &Value, pattern: &Pattern) -> Result<usize, Error> {
        if pattern == value {
            Ok(self.measure(value))
        } else {
            Err(format!("{pattern:?} refuses {value:?}"))
        }
    }
}

/// Matches a text of its own length. The bound on `Pattern` names the value, so it also applies to
/// the pointer, which the provider behind it never asks.
#[derive(Debug)]
pub struct OfLength(pub usize);

impl PartialEq<String> for OfLength {
    fn eq(&self, other: &String) -> bool {
        self.0 == other.len()
    }
}

impl PartialEq<AnyText> for OfLength {
    fn eq(&self, _other: &AnyText) -> bool {
        unreachable!("the comparison is that of the value")
    }
}

pub type AnyText = Box<dyn DynDispatchChecker<App, OfLength>>;

pub struct App;

impl CanMeasure<String> for App {
    fn measure(&self, value: &String) -> usize {
        value.len()
    }
}

impl CanMeasure<AnyText> for App {
    fn measure(&self, _value: &AnyText) -> usize {
        unreachable!("the measure is that of the value")
    }
}

delegate_components! {
    App {
        open CheckerComponent;

        ErrorTypeProviderComponent: UseType<String>,

        @CheckerComponent.String.OfLength: CheckLength,
        @CheckerComponent.AnyText.OfLength: UseDynDispatch,
    }
}

check_components! {
    App {
        CheckerComponent: [(String, OfLength), (AnyText, OfLength)],
    }
}

// Concern: one supertrait of the context and one bound of `Pattern` name the value, and each could
//   take the bound beside it out of the dyn-compatible trait, which needs `HasErrorType` for its
//   output.
// Handled: the split works on single bounds.
// Property: for all values `v` and patterns `p`, a checked trait object of `v` gives the result of
//   `v` itself, the context's error included.
// Inputs: a pattern that matches the value, and one that does not.
#[test]
fn a_bound_that_names_the_value_leaves_the_others_to_the_dyn_trait() {
    let text: AnyText = Box::new("abc".to_owned());

    assert_eq!(App.check(&text, &OfLength(3)), Ok(3));
    assert_eq!(
        App.check(&text, &OfLength(2)),
        Err("OfLength(2) refuses \"abc\"".to_owned())
    );
}

pub trait Named {
    fn name(&self) -> String;
}

/// Passes the trait through the pointer. Without it, a `Box<dyn ..>` would not meet the component's
/// bound on its value.
impl<T: ?Sized + Named> Named for Box<T> {
    fn name(&self) -> String {
        (**self).name()
    }
}

#[cgp_component(NameGreeter)]
#[derive_dyn_dispatch]
pub trait CanGreetNamed<Value: ?Sized + Named> {
    fn greet_named(&self, #[dispatch] value: &Value) -> String;
}

#[cgp_impl(new GreetByName)]
impl<Value: ?Sized + Named> NameGreeter<Value> {
    fn greet_named(&self, value: &Value) -> String {
        format!("Hello, {}!", value.name())
    }
}

pub struct Ada;

impl Named for Ada {
    fn name(&self) -> String {
        "Ada".to_owned()
    }
}

pub type AnyNamed = Box<dyn DynDispatchNameGreeter<NameApp>>;

pub struct NameApp;

delegate_components! {
    NameApp {
        open NameGreeterComponent;

        @NameGreeterComponent.Ada: GreetByName,
        @NameGreeterComponent.AnyNamed: UseDynDispatch,
    }
}

// Property: a bound on the value, here one of the program's own, is a supertrait of the
//   dyn-compatible trait, so code can use it on the trait object.
// Inputs: a component that also allows an unsized value, whose `?Sized` no supertrait can have.
#[test]
fn a_bound_on_the_value_becomes_a_supertrait() {
    let named: AnyNamed = Box::new(Ada);

    assert_eq!(NameApp.greet_named(&named), "Hello, Ada!");
    assert_eq!(named.name(), "Ada");
}
