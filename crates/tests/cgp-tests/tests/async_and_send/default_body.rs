//! An `async` method with a default body under `#[async_trait]`.
//!
//! The attribute allows the lint `async_fn_in_trait` on the trait and leaves its methods as they
//! are, so a default body is the body of an `async fn`: the future owns every parameter until it
//! completes, and the body is checked against the declared return type. A component's default body
//! reaches its provider trait the same way, so an empty provider inherits it.
//!
//! See cgp-knowledge-base/cgp/reference/macros/async_trait.md.

use core::cell::RefCell;
use core::fmt::Display;

use cgp::prelude::*;
use futures::executor::block_on;

/// The events of one call, in their order.
type Events = RefCell<Vec<&'static str>>;

/// Records its name when it is dropped.
pub struct Guard<'a>(&'static str, &'a Events);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

#[async_trait]
pub trait CanCount {
    async fn add(&self, mut value: u32, extra: u32) -> u32 {
        value += extra;
        value
    }

    async fn describe(&self, value: u32) -> Result<Box<dyn Display>, u32> {
        Ok(Box::new(value))
    }

    async fn hold_named(&self, events: &Events, _guard: Guard<'_>) {
        events.borrow_mut().push("body");
    }

    async fn hold_ignored(&self, events: &Events, _: Guard<'_>) {
        events.borrow_mut().push("body");
    }

    async fn hold_pattern(&self, events: &Events, (_first, _): (Guard<'_>, Guard<'_>)) {
        events.borrow_mut().push("body");
    }

    async fn hold_self(self, events: &Events)
    where
        Self: Sized,
    {
        events.borrow_mut().push("body");
    }
}

pub struct Counter;

impl CanCount for Counter {}

impl CanCount for Guard<'_> {}

#[cgp_component(Greeter)]
#[async_trait]
pub trait CanGreet {
    async fn greet(&self, name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cgp_impl(new GreetByDefault)]
impl Greeter {}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetByDefault,
    }
}

// Property: a default body runs as the body of an `async fn`, with a `mut` parameter, a coercion to
//   the declared return type, and in a provider that inherits it.
#[test]
fn test_default_body_runs_as_future() {
    assert_eq!(block_on(Counter.add(2, 3)), 5);
    assert_eq!(block_on(App.greet("World")), "Hello, World!");
    assert_eq!(
        block_on(Counter.describe(7)).map(|value| value.to_string()),
        Ok("7".to_owned()),
    );
}

/// Calls a method with a list of events, and returns what happened before the future ran and what
/// happened in all.
fn trace<F: Future>(call: impl FnOnce(&'static Events) -> F) -> [Vec<&'static str>; 2] {
    let events: &'static Events = Box::leak(Box::default());

    let future = call(events);
    let before = events.borrow().clone();

    block_on(future);

    [before, events.borrow().clone()]
}

// Property: for each way to write a parameter that the body does not use, the future drops the
//   argument after its body has run, and not when the method is called.
#[test]
fn test_default_body_owns_its_parameters() {
    let expected = |names: &[&'static str]| [vec![], [&["body"], names].concat()];

    assert_eq!(
        trace(|events| Counter.hold_named(events, Guard("named", events))),
        expected(&["named"]),
    );
    assert_eq!(
        trace(|events| Counter.hold_ignored(events, Guard("ignored", events))),
        expected(&["ignored"]),
    );
    assert_eq!(
        trace(|events| {
            Counter.hold_pattern(events, (Guard("first", events), Guard("second", events)))
        }),
        expected(&["first", "second"]),
    );
    assert_eq!(
        trace(|events| Guard("self", events).hold_self(events)),
        expected(&["self"]),
    );
}
