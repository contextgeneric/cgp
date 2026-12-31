use cgp::prelude::*;
use cgp_handler::{AsyncComputer, AsyncComputerComponent, Computer, ComputerComponent};

use crate::monadic::ident::IdentMonadic;
use crate::traits::{MonadLayer, MonadicBind, MonadicTrans};

/// The monad that continues on a step's `Ok` value and stops on the first `Err`, as
/// `Result::and_then` and `?` do. `PipeMonadic` folds a pipeline under it with `AndThen`.
///
/// See
/// [`AndThenMonadic`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct AndThenMonadic;

/// The `and_then` monad as a transformer over a base monad `M`, so monads stack over nested
/// results.
///
/// See
/// [`AndThenMonadicTrans`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct AndThenMonadicTrans<M>(pub PhantomData<M>);

impl<M> MonadicTrans<M> for AndThenMonadic {
    type Stacked = AndThenMonadicTrans<M>;
}

impl<M1, M2, M3> MonadicTrans<M2> for AndThenMonadicTrans<M1>
where
    M1: MonadicTrans<M2, Stacked = M3>,
{
    type Stacked = AndThenMonadicTrans<M3>;
}

impl<M, Provider> MonadicBind<Provider> for AndThenMonadicTrans<M>
where
    M: MonadicBind<AndThen<M, Provider>>,
{
    type Bound = M::Bound;
}

impl<Provider> MonadicBind<Provider> for AndThenMonadic {
    type Bound = AndThen<IdentMonadic, Provider>;
}
/// The per-step provider of the `and_then` monad: run the continuation on a step's `Ok` value and
/// stop on `Err`. `PipeMonadic` composes it under `AndThenMonadic`.
///
/// See [`AndThen`](https://contextgeneric.dev/docs/reference/providers/monad/and_then).
pub struct AndThen<M, Cont>(pub PhantomData<(M, Cont)>);

impl<T, E> MonadLayer<Result<T, E>> for AndThenMonadic {
    type Value = T;

    fn lift(value: T) -> Result<T, E> {
        Ok(value)
    }
}

impl<T, E, Output, M> MonadLayer<Output> for AndThenMonadicTrans<M>
where
    M: MonadLayer<Output, Value = Result<T, E>>,
{
    type Value = T;

    fn lift(value: T) -> Output {
        M::lift(Ok(value))
    }
}

#[cgp_provider]
impl<Context, Code, T1, T2, E, M, Cont> Computer<Context, Code, Result<T1, E>> for AndThen<M, Cont>
where
    Cont: Computer<Context, Code, T1>,
    M: MonadLayer<Cont::Output, Value = Result<T2, E>>,
{
    type Output = Cont::Output;

    fn compute(context: &Context, code: PhantomData<Code>, input: Result<T1, E>) -> Self::Output {
        match input {
            Ok(value) => Cont::compute(context, code, value),
            Err(err) => M::lift(Err(err)),
        }
    }
}

#[cgp_provider]
impl<Context, Code, T1, T2, E, M, Cont> AsyncComputer<Context, Code, Result<T1, E>>
    for AndThen<M, Cont>
where
    Cont: AsyncComputer<Context, Code, T1>,
    M: MonadLayer<Cont::Output, Value = Result<T2, E>>,
{
    type Output = Cont::Output;

    async fn compute_async(
        context: &Context,
        code: PhantomData<Code>,
        input: Result<T1, E>,
    ) -> Self::Output {
        match input {
            Ok(value) => Cont::compute_async(context, code, value).await,
            Err(err) => M::lift(Err(err)),
        }
    }
}
