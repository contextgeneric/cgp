//! Dispatch through the handler traits that `cgp-handler` marks with `#[derive_dispatch]` and
//! `#[dispatch] input`: `CanCompute`, `CanComputeRef`, `CanTryCompute`, `CanTryComputeRef`,
//! `CanComputeAsync`, `CanComputeAsyncRef`, `CanHandle`, and `CanHandleRef`. Each is wired per code
//! and input with `open`, so the enum's entry is `UseDispatch` and each payload's is its own
//! provider.
//!
//! Each expected value is the same call on the payload, which reaches the payload's provider
//! through its own entry without passing through the walk.
//!
//! See cgp-knowledge-base/cgp/reference/components/handler.md (Dispatching an enum input) and
//! cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

use core::marker::PhantomData;

use cgp::core::component::UseDispatch;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, AsyncComputerRef, AsyncComputerRefComponent, CanCompute,
    CanComputeAsync, CanComputeAsyncRef, CanComputeRef, CanHandle, CanHandleRef, CanTryCompute,
    CanTryComputeRef, Computer, ComputerComponent, ComputerRef, ComputerRefComponent, Handler,
    HandlerComponent, HandlerRef, HandlerRefComponent, TryComputer, TryComputerComponent,
    TryComputerRef, TryComputerRefComponent,
};
use cgp::prelude::*;

#[derive(Debug, CgpData)]
pub enum FooBar {
    Foo(Foo),
    Bar(Bar),
}

#[derive(Debug)]
pub struct Foo(pub u32);

#[derive(Debug)]
pub struct Bar(pub String);

pub struct Show;

#[cgp_impl(new ShowFoo)]
impl Computer<Show, Foo> {
    type Output = String;

    fn compute(&self, _code: PhantomData<Show>, input: Foo) -> String {
        format!("foo {}", input.0)
    }
}

#[cgp_impl(new ShowBar)]
impl Computer<Show, Bar> {
    type Output = String;

    fn compute(&self, _code: PhantomData<Show>, input: Bar) -> String {
        format!("bar {}", input.0)
    }
}

#[cgp_impl(new MeasureFoo)]
impl ComputerRef<Show, Foo> {
    type Output = usize;

    fn compute_ref(&self, _code: PhantomData<Show>, input: &Foo) -> usize {
        input.0 as usize
    }
}

#[cgp_impl(new MeasureBar)]
impl ComputerRef<Show, Bar> {
    type Output = usize;

    fn compute_ref(&self, _code: PhantomData<Show>, input: &Bar) -> usize {
        input.0.len()
    }
}

#[cgp_impl(new CheckFoo)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl TryComputer<Show, Foo> {
    type Output = u32;

    fn try_compute(&self, _code: PhantomData<Show>, input: Foo) -> Result<u32, Error> {
        if input.0 > 0 {
            Ok(input.0)
        } else {
            Err(Self::raise_error("zero foo".to_owned()))
        }
    }
}

#[cgp_impl(new CheckBar)]
#[use_type(HasErrorType.Error)]
impl TryComputer<Show, Bar> {
    type Output = u32;

    fn try_compute(&self, _code: PhantomData<Show>, input: Bar) -> Result<u32, Error> {
        Ok(input.0.len() as u32)
    }
}

#[cgp_impl(new CheckFooRef)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl TryComputerRef<Show, Foo> {
    type Output = u32;

    fn try_compute_ref(&self, _code: PhantomData<Show>, input: &Foo) -> Result<u32, Error> {
        if input.0 > 0 {
            Ok(input.0 * 2)
        } else {
            Err(Self::raise_error("zero foo ref".to_owned()))
        }
    }
}

#[cgp_impl(new CheckBarRef)]
#[use_type(HasErrorType.Error)]
impl TryComputerRef<Show, Bar> {
    type Output = u32;

    fn try_compute_ref(&self, _code: PhantomData<Show>, input: &Bar) -> Result<u32, Error> {
        Ok(input.0.len() as u32 * 2)
    }
}

#[cgp_impl(new GreetFoo)]
impl AsyncComputer<Show, Foo> {
    type Output = String;

    async fn compute_async(&self, _code: PhantomData<Show>, input: Foo) -> String {
        format!("async foo {}", input.0)
    }
}

#[cgp_impl(new GreetBar)]
impl AsyncComputer<Show, Bar> {
    type Output = String;

    async fn compute_async(&self, _code: PhantomData<Show>, input: Bar) -> String {
        format!("async bar {}", input.0)
    }
}

#[cgp_impl(new GreetFooRef)]
impl AsyncComputerRef<Show, Foo> {
    type Output = String;

    async fn compute_async_ref(&self, _code: PhantomData<Show>, input: &Foo) -> String {
        format!("async ref foo {}", input.0)
    }
}

#[cgp_impl(new GreetBarRef)]
impl AsyncComputerRef<Show, Bar> {
    type Output = String;

    async fn compute_async_ref(&self, _code: PhantomData<Show>, input: &Bar) -> String {
        format!("async ref bar {}", input.0)
    }
}

#[cgp_impl(new HandleFoo)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl Handler<Show, Foo> {
    type Output = String;

    async fn handle(&self, _code: PhantomData<Show>, input: Foo) -> Result<String, Error> {
        if input.0 > 0 {
            Ok(format!("handled foo {}", input.0))
        } else {
            Err(Self::raise_error("unhandled foo".to_owned()))
        }
    }
}

#[cgp_impl(new HandleBar)]
#[use_type(HasErrorType.Error)]
impl Handler<Show, Bar> {
    type Output = String;

    async fn handle(&self, _code: PhantomData<Show>, input: Bar) -> Result<String, Error> {
        Ok(format!("handled bar {}", input.0))
    }
}

#[cgp_impl(new HandleFooRef)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl HandlerRef<Show, Foo> {
    type Output = String;

    async fn handle_ref(&self, _code: PhantomData<Show>, input: &Foo) -> Result<String, Error> {
        if input.0 > 0 {
            Ok(format!("handled ref foo {}", input.0))
        } else {
            Err(Self::raise_error("unhandled foo ref".to_owned()))
        }
    }
}

#[cgp_impl(new HandleBarRef)]
#[use_type(HasErrorType.Error)]
impl HandlerRef<Show, Bar> {
    type Output = String;

    async fn handle_ref(&self, _code: PhantomData<Show>, input: &Bar) -> Result<String, Error> {
        Ok(format!("handled ref bar {}", input.0))
    }
}

pub struct App;

delegate_components! {
    App {
        open {
            ComputerComponent,
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        };

        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,

        @ComputerComponent.Show.Foo: ShowFoo,
        @ComputerComponent.Show.Bar: ShowBar,
        @ComputerComponent.Show.FooBar: UseDispatch,

        @ComputerRefComponent.Show.Foo: MeasureFoo,
        @ComputerRefComponent.Show.Bar: MeasureBar,
        @ComputerRefComponent.Show.FooBar: UseDispatch,

        @TryComputerComponent.Show.Foo: CheckFoo,
        @TryComputerComponent.Show.Bar: CheckBar,
        @TryComputerComponent.Show.FooBar: UseDispatch,

        @TryComputerRefComponent.Show.Foo: CheckFooRef,
        @TryComputerRefComponent.Show.Bar: CheckBarRef,
        @TryComputerRefComponent.Show.FooBar: UseDispatch,

        @AsyncComputerComponent.Show.Foo: GreetFoo,
        @AsyncComputerComponent.Show.Bar: GreetBar,
        @AsyncComputerComponent.Show.FooBar: UseDispatch,

        @AsyncComputerRefComponent.Show.Foo: GreetFooRef,
        @AsyncComputerRefComponent.Show.Bar: GreetBarRef,
        @AsyncComputerRefComponent.Show.FooBar: UseDispatch,

        @HandlerComponent.Show.Foo: HandleFoo,
        @HandlerComponent.Show.Bar: HandleBar,
        @HandlerComponent.Show.FooBar: UseDispatch,

        @HandlerRefComponent.Show.Foo: HandleFooRef,
        @HandlerRefComponent.Show.Bar: HandleBarRef,
        @HandlerRefComponent.Show.FooBar: UseDispatch,
    }
}

check_components! {
    App {
        [
            ComputerComponent,
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ]: (Show, FooBar),
    }
}

const SHOW: PhantomData<Show> = PhantomData;

fn block_on<F: core::future::Future>(future: F) -> F::Output {
    futures::executor::block_on(future)
}

// Property: for all variants `V(p)`, `App.compute(SHOW, FooBar::V(p))` returns
//   `App.compute(SHOW, p)`, and the dispatched `Output` is the variants' agreed `String`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `CanCompute` marks its owned `input`, its second type parameter, so the walk takes the
//   owned extractor and carries `Code` through unchanged.
#[test]
fn compute_dispatches_an_owned_input() {
    assert_eq!(
        App.compute(SHOW, FooBar::Foo(Foo(1))),
        App.compute(SHOW, Foo(1))
    );
    assert_eq!(
        App.compute(SHOW, FooBar::Bar(Bar("x".into()))),
        App.compute(SHOW, Bar("x".into()))
    );
}

// Property: for all variants `V(p)`, `App.compute_ref(SHOW, &FooBar::V(p))` returns
//   `App.compute_ref(SHOW, &p)`.
// Relies on: `#[derive(CgpData)]`'s borrowed extractors.
// Reaches: `CanComputeRef` marks `input: &Input`, so the walk takes the borrowed extractor.
#[test]
fn compute_ref_dispatches_a_borrowed_input() {
    assert_eq!(
        App.compute_ref(SHOW, &FooBar::Foo(Foo(7))),
        App.compute_ref(SHOW, &Foo(7))
    );
    assert_eq!(
        App.compute_ref(SHOW, &FooBar::Bar(Bar("abc".into()))),
        App.compute_ref(SHOW, &Bar("abc".into()))
    );
}

// Property: for all variants `V(p)`, `App.try_compute(SHOW, FooBar::V(p))` returns
//   `App.try_compute(SHOW, p)`, its error included.
// Relies on: `#[derive(CgpData)]`'s extractors; `RaiseFrom` for the context's `String` error.
// Reaches: `Foo(0)` makes `CheckFoo` raise, so the walk must return the variant's `Err` in the
//   context's imported `Error`; `Foo(4)` and `Bar` take the `Ok` path.
#[test]
fn try_compute_dispatches_success_and_failure() {
    assert_eq!(
        App.try_compute(SHOW, FooBar::Foo(Foo(0))),
        App.try_compute(SHOW, Foo(0))
    );
    assert_eq!(
        App.try_compute(SHOW, FooBar::Foo(Foo(4))),
        App.try_compute(SHOW, Foo(4))
    );
    assert_eq!(
        App.try_compute(SHOW, FooBar::Bar(Bar("ab".into()))),
        App.try_compute(SHOW, Bar("ab".into()))
    );
}

// Property: for all variants `V(p)`, `App.try_compute_ref(SHOW, &FooBar::V(p))` returns
//   `App.try_compute_ref(SHOW, &p)`, its error included.
// Relies on: `#[derive(CgpData)]`'s borrowed extractors; `RaiseFrom` for the `String` error.
// Reaches: the borrowed input combines with the imported `Error`; `Foo(0)` raises.
#[test]
fn try_compute_ref_dispatches_success_and_failure() {
    assert_eq!(
        App.try_compute_ref(SHOW, &FooBar::Foo(Foo(0))),
        App.try_compute_ref(SHOW, &Foo(0))
    );
    assert_eq!(
        App.try_compute_ref(SHOW, &FooBar::Foo(Foo(3))),
        App.try_compute_ref(SHOW, &Foo(3))
    );
    assert_eq!(
        App.try_compute_ref(SHOW, &FooBar::Bar(Bar("abc".into()))),
        App.try_compute_ref(SHOW, &Bar("abc".into()))
    );
}

// Property: for all variants `V(p)`, awaiting `App.compute_async(SHOW, FooBar::V(p))` gives what
//   awaiting `App.compute_async(SHOW, p)` gives.
// Relies on: `#[derive(CgpData)]`'s extractors.
// Reaches: `#[async_trait]` above `#[cgp_component]` rewrote the method to return
//   `impl Future`, so the walk returns a future, which the test runs to completion.
#[test]
fn compute_async_dispatches_an_owned_input() {
    assert_eq!(
        block_on(App.compute_async(SHOW, FooBar::Foo(Foo(2)))),
        block_on(App.compute_async(SHOW, Foo(2)))
    );
    assert_eq!(
        block_on(App.compute_async(SHOW, FooBar::Bar(Bar("y".into())))),
        block_on(App.compute_async(SHOW, Bar("y".into())))
    );
}

// Property: for all variants `V(p)`, awaiting `App.compute_async_ref(SHOW, &FooBar::V(p))` gives
//   what awaiting `App.compute_async_ref(SHOW, &p)` gives.
// Relies on: `#[derive(CgpData)]`'s borrowed extractors.
// Reaches: the borrowed input combines with the `#[async_trait]` method.
#[test]
fn compute_async_ref_dispatches_a_borrowed_input() {
    assert_eq!(
        block_on(App.compute_async_ref(SHOW, &FooBar::Foo(Foo(5)))),
        block_on(App.compute_async_ref(SHOW, &Foo(5)))
    );
    assert_eq!(
        block_on(App.compute_async_ref(SHOW, &FooBar::Bar(Bar("z".into())))),
        block_on(App.compute_async_ref(SHOW, &Bar("z".into())))
    );
}

// Property: for all variants `V(p)`, awaiting `App.handle(SHOW, FooBar::V(p))` gives what
//   awaiting `App.handle(SHOW, p)` gives, its error included.
// Relies on: `#[derive(CgpData)]`'s extractors; `RaiseFrom` for the `String` error.
// Reaches: `CanHandle` combines the `#[async_trait]` method with the imported `Error`; `Foo(0)`
//   raises inside the awaited future.
#[test]
fn handle_dispatches_success_and_failure() {
    assert_eq!(
        block_on(App.handle(SHOW, FooBar::Foo(Foo(0)))),
        block_on(App.handle(SHOW, Foo(0)))
    );
    assert_eq!(
        block_on(App.handle(SHOW, FooBar::Foo(Foo(2)))),
        block_on(App.handle(SHOW, Foo(2)))
    );
    assert_eq!(
        block_on(App.handle(SHOW, FooBar::Bar(Bar("s".into())))),
        block_on(App.handle(SHOW, Bar("s".into())))
    );
}

// Property: for all variants `V(p)`, awaiting `App.handle_ref(SHOW, &FooBar::V(p))` gives what
//   awaiting `App.handle_ref(SHOW, &p)` gives, its error included.
// Relies on: `#[derive(CgpData)]`'s borrowed extractors; `RaiseFrom` for the `String` error.
// Reaches: `CanHandleRef` combines every form: a borrowed input, the `#[async_trait]` method,
//   and the imported `Error`; `Foo(0)` raises.
#[test]
fn handle_ref_dispatches_success_and_failure() {
    assert_eq!(
        block_on(App.handle_ref(SHOW, &FooBar::Foo(Foo(0)))),
        block_on(App.handle_ref(SHOW, &Foo(0)))
    );
    assert_eq!(
        block_on(App.handle_ref(SHOW, &FooBar::Foo(Foo(6)))),
        block_on(App.handle_ref(SHOW, &Foo(6)))
    );
    assert_eq!(
        block_on(App.handle_ref(SHOW, &FooBar::Bar(Bar("t".into())))),
        block_on(App.handle_ref(SHOW, &Bar("t".into())))
    );
}

fn assert_send<T: Send>(value: T) -> T {
    value
}

// Concern: the walk's futures carry no `Send` bound, like every `#[async_trait]` future, so a
//   caller that spawns a dispatched handler on a work-stealing executor could lose `Send`.
// Handled: for the concrete context `App`, the walk's future is an opaque `impl Future`, whose
//   auto traits follow its body. The future is therefore `Send` when every variant's future is.
// Property: for the concrete `App` and `FooBar`, the futures of `handle` and `compute_async` are
//   `Send`, and awaiting them gives the payload's result.
#[test]
fn dispatched_owned_input_futures_are_send() {
    let handled = assert_send(App.handle(SHOW, FooBar::Bar(Bar("s".into()))));
    assert_eq!(
        block_on(handled),
        block_on(App.handle(SHOW, Bar("s".into())))
    );

    let computed = assert_send(App.compute_async(SHOW, FooBar::Foo(Foo(8))));
    assert_eq!(
        block_on(computed),
        block_on(App.compute_async(SHOW, Foo(8)))
    );
}

// Concern: a borrowed input's walk could take the borrow's lifetime as a parameter of the walk
//   trait. rustc cannot then prove the dispatched future `Send` (rust-lang issue 100013), though
//   each variant's own future is.
// Handled: the walk of an async method takes no lifetime parameter when its signature names the
//   borrow only in the marked argument, and reads the payload through `Borrow`.
// Property: for the concrete `App` and a local `FooBar`, the futures of `handle_ref` and
//   `compute_async_ref` are `Send`, and awaiting them gives the payload's result.
// Reaches: each input is a local value, so its borrow is shorter than `'static`.
#[test]
fn dispatched_borrowed_input_futures_are_send() {
    let input = FooBar::Bar(Bar("s".into()));
    let handled = assert_send(App.handle_ref(SHOW, &input));
    assert_eq!(
        block_on(handled),
        block_on(App.handle_ref(SHOW, &Bar("s".into())))
    );

    let input = FooBar::Foo(Foo(8));
    let computed = assert_send(App.compute_async_ref(SHOW, &input));
    assert_eq!(
        block_on(computed),
        block_on(App.compute_async_ref(SHOW, &Foo(8)))
    );
}
