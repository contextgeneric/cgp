//! The runners and the runtime have paths in `DefaultNamespace`: both runners under
//! `@cgp.extra.run`, and the runtime's type and getter under `@cgp.extra.runtime`. The check fails
//! to compile if the route of a component stops resolving at its path.
//!
//! See cgp-knowledge-base/cgp/reference/components/runner.md and
//! cgp-knowledge-base/cgp/reference/components/has_runtime.md.

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::impls::UseField;
use cgp::extra::run::{Runner, RunnerComponent, SendRunner, SendRunnerComponent};
use cgp::extra::runtime::{RuntimeGetterComponent, RuntimeTypeProviderComponent};
use cgp::prelude::*;

pub struct Task;

pub struct RunNothing;

#[cgp_impl(RunNothing)]
#[use_type(HasErrorType.Error)]
impl<Code> Runner<Code> {
    async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error> {
        Ok(())
    }
}

// The context is concrete, since only then is the future known to be `Send`.
#[cgp_impl(RunNothing)]
impl SendRunner<Task> for App {
    async fn send_run(&self, _code: PhantomData<Task>) -> Result<(), String> {
        Ok(())
    }
}

#[derive(HasField)]
pub struct App {
    pub executor: u8,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
        @cgp.extra.run: RunNothing,
        @cgp.extra.runtime.RuntimeTypeProviderComponent: UseType<u8>,
        @cgp.extra.runtime.RuntimeGetterComponent: UseField<Symbol!("executor")>,
    }
}

check_components! {
    App {
        ErrorTypeProviderComponent,
        [
            RunnerComponent,
            SendRunnerComponent,
        ]: Task,
        RuntimeTypeProviderComponent,
        RuntimeGetterComponent,
    }
}
