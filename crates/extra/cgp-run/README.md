# cgp-run

In [Context-Generic Programming (CGP)](https://contextgeneric.dev/), each context chooses how a
trait is implemented, and the tasks of an application can be chosen in the same way. `cgp-run`
provides the components for them. A type names the task, and the context wires a provider that runs
it:

```rust,ignore
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::run::{CanRun, Runner, RunnerComponent};
use cgp::prelude::*;

pub struct SendReport;

#[cgp_impl(new PrintReport)]
#[use_type(HasErrorType.Error)]
impl Runner<SendReport> {
    async fn run(&self, _code: PhantomData<SendReport>) -> Result<(), Error> {
        println!("the report");
        Ok(())
    }
}

pub struct App;

delegate_components! {
    App {
        open RunnerComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @RunnerComponent.SendReport: PrintReport,
    }
}

fn main() {
    // `run` returns a future of the result, which any executor can run.
    let _future = App.run(PhantomData::<SendReport>);
}
```

A context that hands a task to another thread uses `CanSendRun`, whose future is `Send`.

Projects reach the runners through the `cgp` crate, which re-exports them as `cgp::extra::run`, so
they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the example does. The website's
reference has a page for each of them:
[`CanRun`](https://contextgeneric.dev/docs/reference/components/runner) and
[`CanSendRun`](https://contextgeneric.dev/docs/reference/components/send_runner).

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
