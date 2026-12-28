//! The handlers that hold no computation of their own: `ReturnInput`, which gives its input back,
//! and `UseField`, which passes the call to the value of a field.
//!
//! See cgp-knowledge-base/cgp/reference/providers/handler_combinators.md and
//! cgp-knowledge-base/cgp/reference/components/computer.md.

use cgp::core::error::ErrorOnly;
use cgp::core::field::impls::UseField;
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, Computer, ComputerComponent, Handler, ReturnInput,
    TryComputer,
};
use cgp::prelude::*;
use futures::executor::block_on;

const CODE: PhantomData<()> = PhantomData;

// Property: for all inputs `x`, `ReturnInput` gives `x` for each of its four members, as a success
//   for the fallible ones.
#[test]
fn return_input_gives_the_input_back() {
    let context = ErrorOnly::<&'static str>::default();
    let input = || String::from("input");

    assert_eq!(ReturnInput::compute(&context, CODE, input()), "input");
    assert_eq!(
        ReturnInput::try_compute(&context, CODE, input()),
        Ok(input())
    );
    assert_eq!(
        block_on(ReturnInput::compute_async(&context, CODE, input())),
        "input",
    );
    assert_eq!(
        block_on(ReturnInput::handle(&context, CODE, input())),
        Ok(input()),
    );
}

#[cgp_impl(new AddOffset)]
impl<Code> Computer<Code, u64> {
    type Output = u64;

    fn compute(&self, _code: PhantomData<Code>, input: u64, #[implicit] offset: u64) -> u64 {
        input + offset
    }
}

#[cgp_impl(new SubtractOffset)]
impl<Code> AsyncComputer<Code, u64> {
    type Output = u64;

    async fn compute_async(
        &self,
        _code: PhantomData<Code>,
        input: u64,
        #[implicit] offset: u64,
    ) -> u64 {
        input - offset
    }
}

#[derive(HasField)]
pub struct Inner {
    pub offset: u64,
}

delegate_components! {
    Inner {
        ComputerComponent: AddOffset,
        AsyncComputerComponent: SubtractOffset,
    }
}

#[derive(HasField)]
pub struct Outer {
    pub inner: Inner,
}

delegate_components! {
    Outer {
        [
            ComputerComponent,
            AsyncComputerComponent,
        ]:
            UseField<Symbol!("inner")>,
    }
}

// Property: for all inputs, a context that wires a member to `UseField<Tag>` gives what the field's
//   value gives for the same member, computed with the value's own fields.
#[test]
fn use_field_passes_the_call_to_the_field() {
    // In scope here alone, since `ReturnInput::compute` above would be ambiguous beside them.
    use cgp::extra::handler::{CanCompute, CanComputeAsync};

    let outer = Outer {
        inner: Inner { offset: 3 },
    };

    assert_eq!(outer.compute(CODE, 10), 13);
    assert_eq!(block_on(outer.compute_async(CODE, 10)), 7);
}
