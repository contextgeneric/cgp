# cgp-macro-extra

In [Context-Generic Programming (CGP)](https://contextgeneric.dev/), each pluggable implementation
of a trait is a provider, and a handler provider can be as small as one function. `cgp-macro-extra`
writes such providers for you. `#[cgp_computer]` turns a function into a `Computer` provider, and
`#[cgp_producer]` turns a function without inputs into a `Producer`. Here a computer adds two
numbers for an application:

```rust,ignore
use core::marker::PhantomData;

use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[cgp_computer]
fn add(a: u64, b: u64) -> u64 {
    a + b
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: Add,
    }
}

fn main() {
    assert_eq!(App.compute(PhantomData::<()>, (1, 2)), 3);
}
```

Projects use these macros through `cgp::prelude`, so they depend on
[`cgp`](https://crates.io/crates/cgp) alone, as the example does. The website's reference has a page
for each of them:
[`#[cgp_computer]`](https://contextgeneric.dev/docs/reference/macros/cgp_computer) and
[`#[cgp_producer]`](https://contextgeneric.dev/docs/reference/macros/cgp_producer).

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
