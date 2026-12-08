[![Crates.io](https://img.shields.io/crates/v/cgp-error-anyhow.svg)](https://crates.io/crates/cgp-error-anyhow)
[![Docs.rs](https://docs.rs/cgp-error-anyhow/badge.svg)](https://docs.rs/cgp-error-anyhow)
![License](https://img.shields.io/badge/license-Apache_2.0-blue.svg)

# cgp-error-anyhow: anyhow as a context's error type

`cgp-error-anyhow` makes [`anyhow::Error`](https://docs.rs/anyhow) the abstract error type of a
[Context-Generic Programming (CGP)](https://contextgeneric.dev) context, and supplies the providers
that raise errors into it and add context to it. Code written against `HasErrorType`,
`CanRaiseError`, and `CanWrapError` stays generic, and only the context's wiring names anyhow.

**[Website](https://contextgeneric.dev/) · [Modular error handling](https://contextgeneric.dev/docs/concepts/modular-error-handling) · [The error components](https://contextgeneric.dev/docs/reference/components/has_error_type)**

Each provider goes into the wiring under the components its row names:

| Provider | Wire it to | What it does |
|---|---|---|
| `UseAnyhowError` | `ErrorTypeProviderComponent` | sets the context's `Error` to `anyhow::Error` |
| `RaiseAnyhowError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises a standard error without formatting it, so `downcast_ref` still finds it; wraps a `Display + Send + Sync + 'static` detail as anyhow context; raises and wraps the formatted messages of `#[handle_error]` as their text |
| `DebugAnyhowError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises or wraps any `Debug` value as a message formatted with `{:?}` |
| `DisplayAnyhowError` | `ErrorRaiserComponent`, `ErrorWrapperComponent` | raises or wraps any `Display` value as a message formatted with `{}` |

A context that raises standard errors and the formatted messages of `#[handle_error]` wires
`RaiseAnyhowError` to both error components in one line:

```rust,ignore
use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent, ErrorWrapperComponent};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowError};

#[cgp_fn]
#[handle_error]
fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }
    raw.parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseAnyhowError,
        [ErrorRaiserComponent, ErrorWrapperComponent]: RaiseAnyhowError,
    }
}

fn main() {
    let error = App.parse_port("").unwrap_err();
    assert_eq!(format!("{error}"), "no port given");

    let error = App.parse_port("80a").unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "invalid port \"80a\": invalid digit found in string"
    );
}
```

A `String` is not a standard error, so raising one needs `DisplayAnyhowError` or `DebugAnyhowError`,
and the debug form prints it with quotes. Routing it there takes `open ErrorRaiserComponent` and an
entry for each source type, and the formatted messages then need entries of their own:
`@ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseAnyhowError` and the same entry for
`ArgumentsWithContext<'a, App>`.

The crate itself is `no_std` and builds anyhow without its `std` feature. When another crate in the
dependency graph enables that feature, the parts of anyhow that need `std`, such as backtrace
capture, turn on as well.

The crate re-exports `anyhow::Error` as `cgp_error_anyhow::Error`.

