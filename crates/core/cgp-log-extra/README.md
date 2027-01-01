# cgp-log-extra

[Context-Generic Programming (CGP)](https://contextgeneric.dev/) lets each context choose how a
trait is implemented, and its logging extends that choice to where a log call goes. `cgp-log-extra`
holds what CGP's logging magic macros build on: the event a log call passes, with its site, fields,
and values, the `CanFilterLog` component that decides whether a call is wanted before it evaluates
its fields, and `HasCommonLogFields`, for the fields a context adds to every call. The log levels
and the logger components themselves are in [`cgp-log`](https://crates.io/crates/cgp-log).

Each component has its own path under `@cgp.core.log`, so a context that joins CGP's
`DefaultNamespace` can wire the loggers, the filter, and its own fields separately, each at its
path. That also lets a context drop a level by wiring that level's filter to `IgnoreLog`, as this
one does for DEBUG. A dropped call never runs, and an optimized build leaves its code out:

```rust,ignore
use cgp::core::log::{IgnoreLog, LevelDebug, LogFilterComponent};
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog,
    }
}
```

Functions, providers, and modules log through these components with the `#[handle_log]` attribute.
Inside a `#[cgp_fn]` function, a `#[cgp_impl]` provider, or a `#[cgp_module]` module, it turns each
call of `log_trace!` to `log_error!`, such as `log_info!`, into a check of the context's filter
followed by a call of its logger, so a dropped level never evaluates the call's fields.

Projects reach these components through the `cgp` crate, which re-exports them as
`cgp::core::log` beside the items of `cgp-log`, so they depend on
[`cgp`](https://crates.io/crates/cgp) alone, as the example does. The backends that record
through `tracing`, `log`, and `slog` are separate crates in the
[`cgp-crates`](https://github.com/contextgeneric/cgp-crates) repository.

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
