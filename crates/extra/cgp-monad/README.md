# cgp-monad

In [Context-Generic Programming (CGP)](https://contextgeneric.dev/), a computation can be a
component like any other, and several of them can form a pipeline. `cgp-monad` provides the
pipelines that decide after each step whether the next one runs. Under `AndThenMonadic`, a pipeline
stops at its first error, as a chain of `Result::and_then` does:

```rust,ignore
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::extra::monad::monadic::and_then::AndThenMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;

#[cgp_computer]
fn check_even(number: u32) -> Result<u32, String> {
    if number % 2 == 0 { Ok(number) } else { Err(format!("{number} is odd")) }
}

#[cgp_computer]
fn halve(number: u32) -> Result<u32, String> {
    Ok(number / 2)
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: PipeMonadic<AndThenMonadic, Product![CheckEven, Halve, CheckEven]>,
    }
}

fn main() {
    let code = PhantomData::<()>;
    assert_eq!(App.compute(code, 8), Ok(4));
    assert_eq!(App.compute(code, 6), Err("3 is odd".to_owned()));
}
```

`OrElseMonadic` does the opposite: it goes on after an error, and stops at the first success.

Projects reach these pipelines through the `cgp` crate, which re-exports them as
`cgp::extra::monad`, so they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the example
does. The website's reference has a page for its main item,
[`PipeMonadic`](https://contextgeneric.dev/docs/reference/providers/monad/pipe_monadic), and
one on the [monads](https://contextgeneric.dev/docs/reference/providers/monad).

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
