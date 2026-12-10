# cgp-log

[Context-Generic Programming (CGP)](https://contextgeneric.dev/) lets each context choose how a
trait is implemented, and its logging extends that choice to where a log call goes. `cgp-log`
provides the pieces behind it: the log levels as types, the event a log call passes, and the
components that filter and record it. Generic code logs without naming a logging library, and each
context wires the backend that records its calls. Each component also has its own path under
`@cgp.core.log`, so a context that joins CGP's `DefaultNamespace` can wire the loggers, the filter,
and its own fields separately, each at its path. That also lets a context drop a level at compile
time by wiring that level's filter to `IgnoreLog`, as this one does for DEBUG:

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

Functions and providers log through these components with the `#[handle_log]` attribute. Inside a
`#[cgp_fn]` function or a `#[cgp_impl]` provider, it turns each call of `log_trace!` to
`log_error!`, such as `log_info!`, into a check of the context's filter followed by a call of its
logger, so a dropped level never evaluates the call's fields.

Projects reach these components through the `cgp` crate, which re-exports them as
`cgp::core::log`, so they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the example
does. The backends that record through `tracing`, `log`, and `slog` are separate crates in the
[`cgp-crates`](https://github.com/contextgeneric/cgp-crates) repository.

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
