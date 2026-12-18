//! A `#[track_caller]` method of a `#[derive_dispatch]` component, whose payload's provider reads
//! `Location::caller()` through `UseDispatch`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

use core::panic::Location;

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Locator)]
#[derive_dispatch]
pub trait CanLocate<T> {
    #[track_caller]
    fn locate(&self, #[dispatch] value: &T) -> &'static Location<'static>;
}

#[derive(CgpData)]
pub enum FooBar {
    Foo(Foo),
    Bar(Bar),
}

pub struct Foo;

pub struct Bar;

#[cgp_impl(new LocateCaller)]
impl<T> Locator<T> {
    #[track_caller]
    fn locate(&self, _value: &T) -> &'static Location<'static> {
        Location::caller()
    }
}

pub struct App;

delegate_components! {
    App {
        open LocatorComponent;

        @LocatorComponent.[Foo, Bar]: LocateCaller,
        @LocatorComponent.FooBar: UseDispatch,
    }
}

check_components! {
    App {
        LocatorComponent: FooBar,
    }
}

// Concern: `UseDispatch`'s method inherits `#[track_caller]` from the provider trait, but a walk
//   method without it would stop the caller's location at the generated walk, so a provider would
//   see the component's attribute line instead of the call.
// Handled: each walk method takes the provider method's `#[track_caller]`, so the location passes
//   through the walk to the payload's provider.
// Property: for every variant `V(p)` of `FooBar`, `App.locate(&FooBar::V(p))` returns the
//   location of that call, the same file and line as a `Location::caller()` read on the call's
//   line.
// Reaches: `LocateCaller` returns its caller's location, so the result names the dispatched
//   call's line only when every frame from the call to the provider tracks its caller.
#[test]
fn dispatch_keeps_the_callers_location() {
    let (foo, expected_foo) = (App.locate(&FooBar::Foo(Foo)), Location::caller());
    assert_eq!(
        (foo.file(), foo.line()),
        (expected_foo.file(), expected_foo.line())
    );

    let (bar, expected_bar) = (App.locate(&FooBar::Bar(Bar)), Location::caller());
    assert_eq!(
        (bar.file(), bar.line()),
        (expected_bar.file(), expected_bar.line())
    );
}

#[async_trait]
#[cgp_component(Fetcher)]
#[derive_dispatch]
pub trait CanFetch<T> {
    #[track_caller]
    async fn fetch(&self, #[dispatch] value: T) -> u32;
}

#[cgp_impl(new FetchSeven)]
impl<T> Fetcher<T> {
    async fn fetch(&self, _value: T) -> u32 {
        7
    }
}

pub struct AsyncApp;

delegate_components! {
    AsyncApp {
        open FetcherComponent;

        @FetcherComponent.[Foo, Bar]: FetchSeven,
        @FetcherComponent.FooBar: UseDispatch,
    }
}

// Concern: the walk of an `async` method returns `impl Future` from a method that is not `async`,
//   so a copied `#[track_caller]` could fail to compile on it, which would make every
//   `#[track_caller]` async component unusable with `#[derive_dispatch]`.
// Handled: `#[track_caller]` applies to a method that returns `impl Future`, so the walk compiles.
// Property: `AsyncApp` can use `FetcherComponent` for `FooBar`, which needs the walk's trait and
//   impls to compile with the attribute.
check_components! {
    #[check_trait(CheckAsyncCallerLocation)]
    AsyncApp {
        FetcherComponent: FooBar,
    }
}
