use cgp::prelude::*;
use cgp_handler::{AsyncComputer, AsyncComputerComponent, Computer, ComputerComponent};

use crate::monadic::ident::IdentMonadic;
use crate::traits::{MonadLayer, MonadicBind, MonadicTrans};

/// The monad that continues on a step's `Err` value and stops on the first `Ok`, as
/// `Result::or_else` does, for a fallback chain. `PipeMonadic` folds a pipeline under it with
/// `OrElse`.
///
/// See
/// [`OrElseMonadic`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct OrElseMonadic;

/// The `or_else` monad as a transformer over a base monad `M`, so monads stack over nested
/// results.
///
/// See
/// [`OrElseMonadicTrans`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct OrElseMonadicTrans<M>(pub PhantomData<M>);

/// The per-step provider of the `or_else` monad: run the continuation on a step's `Err` value and
/// stop on `Ok`. `PipeMonadic` composes it under `OrElseMonadic`.
///
/// See [`OrElse`](https://contextgeneric.dev/docs/reference/providers/monad/or_else).
pub struct OrElse<M, Cont>(pub PhantomData<(M, Cont)>);

impl<M> MonadicTrans<M> for OrElseMonadic {
    type Stacked = OrElseMonadicTrans<M>;
}

impl<M1, M2, M3> MonadicTrans<M2> for OrElseMonadicTrans<M1>
where
    M1: MonadicTrans<M2, Stacked = M3>,
{
    type Stacked = OrElseMonadicTrans<M3>;
}

impl<M, Provider> MonadicBind<Provider> for OrElseMonadicTrans<M>
where
    M: MonadicBind<OrElse<M, Provider>>,
{
    type Bound = M::Bound;
}

impl<Provider> MonadicBind<Provider> for OrElseMonadic {
    type Bound = OrElse<IdentMonadic, Provider>;
}

impl<T, E> MonadLayer<Result<T, E>> for OrElseMonadic {
    type Value = E;

    fn lift(value: E) -> Result<T, E> {
        Err(value)
    }
}

impl<T, E, Output, M> MonadLayer<Output> for OrElseMonadicTrans<M>
where
    M: MonadLayer<Output, Value = Result<T, E>>,
{
    type Value = E;

    fn lift(value: E) -> Output {
        M::lift(Err(value))
    }
}

#[cgp_provider]
impl<Context, Code, T, E1, E2, M, Cont> Computer<Context, Code, Result<T, E1>> for OrElse<M, Cont>
where
    Cont: Computer<Context, Code, E1>,
    M: MonadLayer<Cont::Output, Value = Result<T, E2>>,
{
    type Output = Cont::Output;

    fn compute(context: &Context, code: PhantomData<Code>, input: Result<T, E1>) -> Self::Output {
        match input {
            Err(err) => Cont::compute(context, code, err),
            Ok(value) => M::lift(Ok(value)),
        }
    }
}

#[cgp_provider]
impl<Context, Code, T, E1, E2, M, Cont> AsyncComputer<Context, Code, Result<T, E1>>
    for OrElse<M, Cont>
where
    Cont: AsyncComputer<Context, Code, E1>,
    M: MonadLayer<Cont::Output, Value = Result<T, E2>>,
{
    type Output = Cont::Output;

    async fn compute_async(
        context: &Context,
        code: PhantomData<Code>,
        input: Result<T, E1>,
    ) -> Self::Output {
        match input {
            Err(err) => Cont::compute_async(context, code, err).await,
            Ok(value) => M::lift(Ok(value)),
        }
    }
}
