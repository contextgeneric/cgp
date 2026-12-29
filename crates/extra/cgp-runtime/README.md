# cgp-runtime

In [Context-Generic Programming (CGP)](https://contextgeneric.dev/), generic code reaches what it
needs through traits, and each context chooses what stands behind them. `cgp-runtime` provides the
traits for a runtime, such as an async runtime or a clock: one for its type, and one for its value.
Here a context has a simple runtime in a field:

```rust,ignore
use cgp::core::field::impls::UseField;
use cgp::extra::runtime::{HasRuntime, RuntimeGetterComponent, RuntimeTypeProviderComponent};
use cgp::prelude::*;

pub struct FixedClock {
    pub now: u64,
}

#[derive(HasField)]
pub struct App {
    pub runtime: FixedClock,
}

delegate_components! {
    App {
        RuntimeTypeProviderComponent: UseType<FixedClock>,
        RuntimeGetterComponent: UseField<Symbol!("runtime")>,
    }
}

fn main() {
    let app = App { runtime: FixedClock { now: 7 } };
    assert_eq!(app.runtime().now, 7);
}
```

Projects reach these traits through the `cgp` crate, which re-exports them as
`cgp::extra::runtime`, so they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the
example does. The website's reference has a page for each of them:
[`HasRuntimeType`](https://contextgeneric.dev/docs/reference/components/has_runtime_type) and
[`HasRuntime`](https://contextgeneric.dev/docs/reference/components/has_runtime).

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
