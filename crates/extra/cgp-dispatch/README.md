# cgp-dispatch

In [Context-Generic Programming (CGP)](https://contextgeneric.dev/), a computation can be a
component like any other, and `cgp-dispatch` provides the combinators that split one between several
providers: they match an enum's variants and pass each payload to its own handler, or build a record
from what the handlers return.

Most programs can start with something shorter, though. An enum that a context wires reaches the
provider of its variant's payload through
[`UseDispatch`](https://contextgeneric.dev/docs/reference/providers/use_dispatch), and a record
whose steps read each other's results is built by functions that
[`#[cgp_builder]`](https://contextgeneric.dev/docs/reference/macros/cgp_builder) chains. The
combinators of this crate serve what those two leave out, such as an enum with extra arguments
beside it, a provider that needs the name of the variant, or a list of independent builders that
each context puts together in its wiring. Here one provider describes every variant by its name:

```rust,ignore
use cgp::core::field::traits::StaticString;
use cgp::core::field::types::Field;
use cgp::extra::dispatch::MatchWithFieldHandlers;
use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Payment {
    Card(u64),
    Cash(u64),
}

#[cgp_impl(new DescribePayment)]
impl<Code, Method: StaticString> Computer<Code, Field<Method, u64>> {
    type Output = String;

    fn compute(&self, _code: PhantomData<Code>, amount: Field<Method, u64>) -> String {
        format!("{}: {}", Method::VALUE, amount.value)
    }
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: MatchWithFieldHandlers<DescribePayment>,
    }
}

fn main() {
    let receipt = App.compute(PhantomData::<()>, Payment::Cash(30));
    assert_eq!(receipt, "Cash: 30");
}
```

Projects reach these combinators through the `cgp` crate, which re-exports them as
`cgp::extra::dispatch`, so they depend on [`cgp`](https://crates.io/crates/cgp) alone, as the
example does. The website's reference has a page for each of its main items, such as
[`MatchWithFieldHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_field_handlers)
for the matcher above,
[`MatchWithHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_handlers)
for a list with one handler per variant, and
[`BuildAndMergeOutputs`](https://contextgeneric.dev/docs/reference/providers/dispatch/build_and_merge_outputs)
for a record built from several providers.

To learn CGP itself, the [CGP website](https://contextgeneric.dev/) starts from a first program, and
the [`cgp` crate's documentation](https://docs.rs/cgp) covers the whole API.
