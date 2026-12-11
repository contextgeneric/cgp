# cgp-log

[Context-Generic Programming (CGP)](https://contextgeneric.dev/) lets each context choose how a
trait is implemented, and its logging extends that choice to where a log call goes. `cgp-log` holds
the core of that logging: the log levels as types, `CanLog` for a call made without a receiver,
`CanLogWithContext` for a call that passes the context along, `IgnoreLog`, which discards every
call, and `LogWithoutContext`, which serves a call that passes the context through the context's
own `CanLog`. Both loggers accept any detail type, so generic code can log through them directly,
without the `#[handle_log]` attribute:

```rust,ignore
use cgp::core::log::{IgnoreLog, LevelInfo, LoggerComponent};
use cgp::prelude::*;

pub fn report_start<Context>()
where
    Context: CanLog<LevelInfo, &'static str>,
{
    Context::log(LevelInfo, "started");
}

pub struct App;

delegate_components! {
    App {
        LoggerComponent: IgnoreLog,
    }
}
```

Each context wires the logger that records its calls, and this `App` discards them. The magic
macros of `#[handle_log]`, such as `log_info!`, build on the same traits: each call passes a
`LogEvent` and asks the context's filter first. The event and the filter belong to
[`cgp-log-extra`](https://crates.io/crates/cgp-log-extra), which holds the parts of CGP's logging
that are more likely to change with production experience.

Projects reach these items through the `cgp` crate, which re-exports them as `cgp::core::log`, so
they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the example does. The backends that
record through `tracing`, `log`, and `slog` are separate crates in the
[`cgp-crates`](https://github.com/contextgeneric/cgp-crates) repository.

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
