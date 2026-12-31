use cgp::prelude::*;

use crate::{
    AsyncComputer, AsyncComputerComponent, Computer, ComputerComponent, Handler, HandlerComponent,
    TryComputer, TryComputerComponent,
};

/// The handler that returns its input unchanged, the neutral stage of a pipeline, as a `Computer`,
/// `TryComputer`, `AsyncComputer`, or `Handler`.
///
/// See [`ReturnInput`](https://contextgeneric.dev/docs/reference/providers/handler/return_input).
pub struct ReturnInput;

#[cgp_provider]
impl<Context, Code, Input> Computer<Context, Code, Input> for ReturnInput {
    type Output = Input;

    fn compute(_context: &Context, _code: PhantomData<Code>, input: Input) -> Self::Output {
        input
    }
}

#[cgp_provider]
impl<Context, Code, Input> TryComputer<Context, Code, Input> for ReturnInput
where
    Context: HasErrorType,
{
    type Output = Input;

    fn try_compute(
        _context: &Context,
        _code: PhantomData<Code>,
        input: Input,
    ) -> Result<Self::Output, Context::Error> {
        Ok(input)
    }
}

#[cgp_provider]
impl<Context, Code, Input> AsyncComputer<Context, Code, Input> for ReturnInput {
    type Output = Input;

    async fn compute_async(
        _context: &Context,
        _code: PhantomData<Code>,
        input: Input,
    ) -> Self::Output {
        input
    }
}

#[cgp_provider]
impl<Context, Code, Input> Handler<Context, Code, Input> for ReturnInput
where
    Context: HasErrorType,
{
    type Output = Input;

    async fn handle(
        _context: &Context,
        _code: PhantomData<Code>,
        input: Input,
    ) -> Result<Self::Output, Context::Error> {
        Ok(input)
    }
}
