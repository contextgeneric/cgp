use cgp::prelude::*;

use crate::{
    AsyncComputer, AsyncComputerComponent, Computer, Handler, HandlerComponent, TryComputer,
};

/// The single-step lift that runs a synchronous `Computer` or `TryComputer` inside an async
/// method, to serve an `AsyncComputer` or `Handler` slot.
///
/// See [`PromoteAsync`](https://contextgeneric.dev/docs/reference/providers/handler/promote_async).
pub struct PromoteAsync<Provider>(pub PhantomData<Provider>);

#[cgp_provider]
impl<Context, Code, Input, Output, Provider> AsyncComputer<Context, Code, Input>
    for PromoteAsync<Provider>
where
    Provider: Computer<Context, Code, Input, Output = Output>,
{
    type Output = Output;

    async fn compute_async(context: &Context, tag: PhantomData<Code>, input: Input) -> Output {
        Provider::compute(context, tag, input)
    }
}

#[cgp_provider]
impl<Context, Code, Input, Output, Provider> Handler<Context, Code, Input>
    for PromoteAsync<Provider>
where
    Context: HasErrorType,
    Provider: TryComputer<Context, Code, Input, Output = Output>,
{
    type Output = Output;

    async fn handle(
        context: &Context,
        tag: PhantomData<Code>,
        input: Input,
    ) -> Result<Output, Context::Error> {
        Provider::try_compute(context, tag, input)
    }
}
