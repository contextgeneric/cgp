use core::ops::Deref;

use cgp::prelude::*;

use crate::{
    AsyncComputer, AsyncComputerComponent, AsyncComputerRef, AsyncComputerRefComponent, Computer,
    ComputerComponent, ComputerRef, ComputerRefComponent, Handler, HandlerComponent, HandlerRef,
    HandlerRefComponent, TryComputer, TryComputerComponent, TryComputerRef,
    TryComputerRefComponent,
};

/// The single-step lift between a handler family member and its …Ref companion: deref an owned
/// input for a …Ref provider, or pass a borrow as the input.
///
/// See [`PromoteRef`](https://contextgeneric.dev/docs/reference/providers/handler/promote_ref).
pub struct PromoteRef<Provider>(pub PhantomData<Provider>);

#[cgp_provider]
impl<Context, Code, Input, Target: ?Sized, Provider> Handler<Context, Code, Input>
    for PromoteRef<Provider>
where
    Context: HasErrorType,
    Provider: HandlerRef<Context, Code, Target>,
    Input: Deref<Target = Target>,
{
    type Output = Provider::Output;

    async fn handle(
        context: &Context,
        tag: PhantomData<Code>,
        input: Input,
    ) -> Result<Self::Output, Context::Error> {
        Provider::handle_ref(context, tag, input.deref()).await
    }
}

#[cgp_provider]
impl<Context, Code, Input: ?Sized, Provider, Output> HandlerRef<Context, Code, Input>
    for PromoteRef<Provider>
where
    Context: HasErrorType,
    Provider: for<'a> Handler<Context, Code, &'a Input, Output = Output>,
{
    type Output = Output;

    async fn handle_ref(
        context: &Context,
        tag: PhantomData<Code>,
        input: &Input,
    ) -> Result<Self::Output, Context::Error> {
        Provider::handle(context, tag, input).await
    }
}

#[cgp_provider]
impl<Context, Code, Input, Target: ?Sized, Provider> AsyncComputer<Context, Code, Input>
    for PromoteRef<Provider>
where
    Provider: AsyncComputerRef<Context, Code, Target>,
    Input: Deref<Target = Target>,
{
    type Output = Provider::Output;

    async fn compute_async(
        context: &Context,
        tag: PhantomData<Code>,
        input: Input,
    ) -> Self::Output {
        Provider::compute_async_ref(context, tag, input.deref()).await
    }
}

#[cgp_provider]
impl<Context, Code, Input: ?Sized, Provider, Output> AsyncComputerRef<Context, Code, Input>
    for PromoteRef<Provider>
where
    Provider: for<'a> AsyncComputer<Context, Code, &'a Input, Output = Output>,
{
    type Output = Output;

    async fn compute_async_ref(
        context: &Context,
        tag: PhantomData<Code>,
        input: &Input,
    ) -> Self::Output {
        Provider::compute_async(context, tag, input).await
    }
}

#[cgp_provider]
impl<Context, Code, Input, Target: ?Sized, Provider> TryComputer<Context, Code, Input>
    for PromoteRef<Provider>
where
    Context: HasErrorType,
    Provider: TryComputerRef<Context, Code, Target>,
    Input: Deref<Target = Target>,
{
    type Output = Provider::Output;

    fn try_compute(
        context: &Context,
        tag: PhantomData<Code>,
        input: Input,
    ) -> Result<Self::Output, Context::Error> {
        Provider::try_compute_ref(context, tag, input.deref())
    }
}

#[cgp_provider]
impl<Context, Code, Input: ?Sized, Provider, Output> TryComputerRef<Context, Code, Input>
    for PromoteRef<Provider>
where
    Context: HasErrorType,
    Provider: for<'a> TryComputer<Context, Code, &'a Input, Output = Output>,
{
    type Output = Output;

    fn try_compute_ref(
        context: &Context,
        tag: PhantomData<Code>,
        input: &Input,
    ) -> Result<Self::Output, Context::Error> {
        Provider::try_compute(context, tag, input)
    }
}

#[cgp_provider]
impl<Context, Code, Input, Target: ?Sized, Provider> Computer<Context, Code, Input>
    for PromoteRef<Provider>
where
    Provider: ComputerRef<Context, Code, Target>,
    Input: Deref<Target = Target>,
{
    type Output = Provider::Output;

    fn compute(context: &Context, tag: PhantomData<Code>, input: Input) -> Self::Output {
        Provider::compute_ref(context, tag, input.deref())
    }
}

#[cgp_provider]
impl<Context, Code, Input: ?Sized, Provider, Output> ComputerRef<Context, Code, Input>
    for PromoteRef<Provider>
where
    Provider: for<'a> Computer<Context, Code, &'a Input, Output = Output>,
{
    type Output = Output;

    fn compute_ref(context: &Context, tag: PhantomData<Code>, input: &Input) -> Self::Output {
        Provider::compute(context, tag, input)
    }
}
