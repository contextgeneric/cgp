//! Spawning an async CGP future onto an executor that requires
//! `Future: Send + 'static`, without annotating `Send` throughout the abstract
//! code.
//!
//! The abstract types (`HasFooType`, `HasBarType`) and the async interfaces
//! (`CanFetchFoo`, `CanFetchBar`, `CanRunFooBar`) carry no explicit `Send`
//! bounds. A future built from them can still be handed to a `tokio::spawn`-like
//! function (here `dummy_spawn`, which demands `Future: Send + 'static`) by
//! implementing a proxy `SendRunner` on the *concrete* context: once the context
//! is concrete, the compiler can prove `Send` for the produced future. This is
//! the workaround CGP uses until Rust's Return Type Notation (RTN) is stabilized.
//!
//! See cgp-knowledge-base/cgp/reference/components/runner.md and
//! cgp-knowledge-base/cgp/concepts/send-bounds.md.

use core::convert::Infallible;
use core::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::traits::HasField;
use cgp::extra::run::{
    CanRun, CanSendRun, Runner, RunnerComponent, SendRunner, SendRunnerComponent,
};
use cgp::prelude::*;
use futures::executor::block_on;

// A spawn function with the bounds of tokio::spawn, which require the Future to
// implement Send + 'static. It runs the future on another thread, and returns
// once the future is done, so that the test can observe its effect.
fn dummy_spawn<F>(future: F)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    thread::spawn(move || block_on(future)).join().unwrap();
}

// The abstract types and interfaces do not contain explicit Send bounds

#[cgp_type]
pub trait HasFooType {
    type Foo;
}

#[cgp_type]
pub trait HasBarType {
    type Bar;
}

#[cgp_component(FooFetcher)]
#[async_trait]
pub trait CanFetchFoo: HasFooType + HasErrorType {
    async fn fetch_foo(&self) -> Result<Self::Foo, Self::Error>;
}

#[cgp_component(BarFetcher)]
#[async_trait]
pub trait CanFetchBar: HasBarType + HasErrorType {
    async fn fetch_bar(&self) -> Result<Self::Bar, Self::Error>;
}

#[cgp_component(FooBarRunner)]
#[async_trait]
pub trait CanRunFooBar: HasFooType + HasBarType + HasErrorType {
    async fn run_foo_bar(&self, foo: &Self::Foo, bar: &Self::Bar) -> Result<(), Self::Error>;
}

// Abstract providers can be implemented without Send bounds

#[cgp_new_provider(RunnerComponent)]
impl<Context, Code> Runner<Context, Code> for RunWithFooBar
where
    Context: CanFetchFoo + CanFetchBar + CanRunFooBar,
{
    async fn run(context: &Context, _code: PhantomData<Code>) -> Result<(), Context::Error> {
        let foo = context.fetch_foo().await?;
        let bar = context.fetch_bar().await?;

        context.run_foo_bar(&foo, &bar).await?;

        Ok(())
    }
}

#[cgp_new_provider(RunnerComponent)]
impl<Context, Code, InCode> Runner<Context, Code> for SpawnAndRun<InCode>
where
    Context: 'static + Send + Clone + CanSendRun<InCode>,
{
    async fn run(context: &Context, _code: PhantomData<Code>) -> Result<(), Context::Error> {
        let context = context.clone();

        dummy_spawn(async move {
            let _ = context.send_run(PhantomData).await;
        });

        Ok(())
    }
}

#[cgp_new_provider]
impl<Context> FooFetcher<Context> for DummyFetchFoo
where
    Context: HasFooType<Foo: Default> + HasErrorType,
{
    async fn fetch_foo(_context: &Context) -> Result<Context::Foo, Context::Error> {
        Ok(Default::default())
    }
}

#[cgp_new_provider]
impl<Context> BarFetcher<Context> for DummyFetchBar
where
    Context: HasBarType<Bar: Default> + HasErrorType,
{
    async fn fetch_bar(_context: &Context) -> Result<Context::Bar, Context::Error> {
        Ok(Default::default())
    }
}

#[cgp_new_provider]
impl<Context> FooBarRunner<Context> for CountRun
where
    Context: HasFooType
        + HasBarType
        + HasErrorType
        + HasField<Symbol!("run_count"), Value = Arc<AtomicUsize>>,
{
    async fn run_foo_bar(
        context: &Context,
        _foo: &Context::Foo,
        _bar: &Context::Bar,
    ) -> Result<(), Context::Error> {
        context
            .get_field(PhantomData)
            .fetch_add(1, Ordering::SeqCst);

        Ok(())
    }
}

// An example App context that has Send-safe implementations

#[derive(Clone, Default, HasField)]
pub struct App {
    pub run_count: Arc<AtomicUsize>,
}

pub struct ActionA;
pub struct ActionB;

delegate_components! {
    App {
        ErrorTypeProviderComponent:
            UseType<Infallible>,
        [
            FooTypeProviderComponent,
            BarTypeProviderComponent,
        ]:
            UseType<()>,
        FooFetcherComponent:
            DummyFetchFoo,
        BarFetcherComponent:
            DummyFetchBar,
        FooBarRunnerComponent:
            CountRun,
        RunnerComponent:
            UseDelegate<new AppRunnerComponents {
                ActionA: RunWithFooBar,
                ActionB: SpawnAndRun<ActionA>,
            }>,
    }
}

// Explicit implementation of SendRunner for App, by forwarding the
// call to Runner that is implemented by `RunWithFooBar`.
// With the concrete context known, the Send bound can be found in the concrete future.

#[cgp_provider]
impl SendRunner<App, ActionA> for App {
    async fn send_run(context: &App, code: PhantomData<ActionA>) -> Result<(), Infallible> {
        context.run(code).await
    }
}

// Property: a task that `SpawnAndRun<ActionA>` spawns has the effect of `run` with the code
//   `ActionA`, once for each call.
#[test]
pub fn test_async_spawn() {
    let app = App::default();
    block_on(app.run(PhantomData::<ActionB>)).unwrap();

    assert_eq!(app.run_count.load(Ordering::SeqCst), 1);
}
